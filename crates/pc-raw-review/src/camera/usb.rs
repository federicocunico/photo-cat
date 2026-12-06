//! Trasporto PTP diretto su USB (classe Still Image, bulk-only), usato su macOS.
//!
//! Su Windows il driver WPD apre la sessione PTP e incapsula i container; qui lo
//! facciamo noi con libusb (`rusb`, libusb compilata dal sorgente):
//! - si cerca un dispositivo Fujifilm (VID 0x04CB) con un'interfaccia che abbia un
//!   endpoint bulk IN e uno bulk OUT (classe 6, oppure vendor-specific);
//! - si apre la sessione PTP (`OpenSession`, transazione 0) e la si chiude al `Drop`;
//! - ogni operazione è: container di comando → container dati opzionale (in un verso
//!   o nell'altro) → container di risposta.
//!
//! Su macOS il demone di sistema `ptpcamerad` (Acquisizione Immagine, Foto) si
//! prende la fotocamera appena viene collegata, e allora l'interfaccia non si
//! può reclamare. In quel caso si chiede a `ptpcamerad` di terminare (è un agente
//! dell'utente, launchd lo riavvia quando serve) e si riprova una volta.

use super::ptp::{op, rc, DataPhase, PtpError, PtpResult, PtpTransport, Response};
use rusb::{Direction, GlobalContext, TransferType};
use std::time::Duration;

/// Produttore USB Fujifilm.
pub const FUJIFILM_VENDOR_ID: u16 = 0x04CB;

const CONTAINER_COMMAND: u16 = 1;
const CONTAINER_DATA: u16 = 2;
const CONTAINER_RESPONSE: u16 = 3;
const HEADER_LEN: usize = 12;

/// Timeout di una singola chiamata bulk. La conversione stessa non blocca il bus
/// (`FujiCamera::convert` interroga gli oggetti), quindi bastano pochi secondi; si
/// lascia margine per le scritture grandi del RAF.
const COMMAND_TIMEOUT: Duration = Duration::from_secs(10);
const DATA_TIMEOUT: Duration = Duration::from_secs(30);
/// Attesa della risposta a OpenSession, prima del reset del dispositivo.
const SESSION_TIMEOUT: Duration = Duration::from_secs(3);
/// Pezzo di una scrittura o lettura bulk (multiplo di 512 e di 1024).
const CHUNK: usize = 1024 * 1024;

fn trace_enabled() -> bool {
    std::env::var("PHOTOCAT_PTP_TRACE").is_ok_and(|v| v == "1")
}

/// Una fotocamera Fujifilm vista sul bus USB.
#[derive(Debug, Clone)]
pub struct UsbDevice {
    pub bus: u8,
    pub address: u8,
    pub product_id: u16,
    /// Nome del prodotto dal descrittore USB (es. "X-T5"), se leggibile.
    pub product: Option<String>,
    interface: u8,
    setting: u8,
    ep_in: u8,
    ep_out: u8,
    max_packet_out: usize,
}

impl UsbDevice {
    pub fn friendly_name(&self) -> String {
        match &self.product {
            Some(name) if !name.trim().is_empty() => name.trim().to_string(),
            _ => format!("Fujifilm USB {:04X}", self.product_id),
        }
    }
}

fn usb_error(error: rusb::Error, context: &str) -> PtpError {
    match error {
        rusb::Error::NoDevice | rusb::Error::NotFound => PtpError::Disconnected,
        rusb::Error::Busy | rusb::Error::Access => PtpError::Busy,
        rusb::Error::Timeout => PtpError::Timeout(context.to_string()),
        other => PtpError::Transport {
            code: libusb_code(other),
            message: format!("{context}: {other}"),
        },
    }
}

fn libusb_code(error: rusb::Error) -> i32 {
    match error {
        rusb::Error::Io => -1,
        rusb::Error::InvalidParam => -2,
        rusb::Error::Access => -3,
        rusb::Error::NoDevice => -4,
        rusb::Error::NotFound => -5,
        rusb::Error::Busy => -6,
        rusb::Error::Timeout => -7,
        rusb::Error::Overflow => -8,
        rusb::Error::Pipe => -9,
        rusb::Error::Interrupted => -10,
        rusb::Error::NoMem => -11,
        rusb::Error::NotSupported => -12,
        _ => -99,
    }
}

/// Interfaccia, alternate setting, endpoint IN, endpoint OUT, pacchetto massimo OUT.
type PtpInterface = (u8, u8, u8, u8, usize);

/// L'interfaccia PTP del dispositivo: la prima con un bulk IN e un bulk OUT,
/// preferendo la classe Still Image (6).
fn ptp_interface(device: &rusb::Device<GlobalContext>) -> Option<PtpInterface> {
    let config = device
        .active_config_descriptor()
        .or_else(|_| device.config_descriptor(0))
        .ok()?;
    let mut best: Option<(bool, PtpInterface)> = None;
    for interface in config.interfaces() {
        for desc in interface.descriptors() {
            let mut ep_in = None;
            let mut ep_out = None;
            for ep in desc.endpoint_descriptors() {
                if ep.transfer_type() != TransferType::Bulk {
                    continue;
                }
                match ep.direction() {
                    Direction::In => ep_in = ep_in.or(Some(ep.address())),
                    Direction::Out => {
                        ep_out = ep_out.or(Some((ep.address(), ep.max_packet_size() as usize)))
                    }
                }
            }
            if let (Some(i), Some((o, packet))) = (ep_in, ep_out) {
                let still = desc.class_code() == 6;
                let found = (
                    desc.interface_number(),
                    desc.setting_number(),
                    i,
                    o,
                    packet.max(1),
                );
                if best.as_ref().is_none_or(|(b, _)| still && !b) {
                    best = Some((still, found));
                }
            }
        }
    }
    best.map(|(_, found)| found)
}

/// Le fotocamere Fujifilm collegate.
pub fn list_devices() -> PtpResult<Vec<UsbDevice>> {
    let devices = rusb::devices().map_err(|e| usb_error(e, "elenco USB"))?;
    let mut found = Vec::new();
    for device in devices.iter() {
        let Ok(descriptor) = device.device_descriptor() else {
            continue;
        };
        if descriptor.vendor_id() != FUJIFILM_VENDOR_ID {
            continue;
        }
        let Some((interface, setting, ep_in, ep_out, max_packet_out)) = ptp_interface(&device)
        else {
            continue;
        };
        // Aprire il dispositivo (senza reclamare interfacce) riesce anche se
        // ptpcamerad lo tiene: serve solo a leggere il nome.
        let product = device
            .open()
            .ok()
            .and_then(|h| h.read_product_string_ascii(&descriptor).ok());
        found.push(UsbDevice {
            bus: device.bus_number(),
            address: device.address(),
            product_id: descriptor.product_id(),
            product,
            interface,
            setting,
            ep_in,
            ep_out,
            max_packet_out,
        });
    }
    Ok(found)
}

pub fn find_fujifilm() -> PtpResult<Option<UsbDevice>> {
    Ok(list_devices()?.into_iter().next())
}

/// Chiede a `ptpcamerad` di lasciare la fotocamera. Restituisce `true` se il
/// processo c'era.
#[cfg(target_os = "macos")]
fn release_from_ptpcamerad() -> bool {
    let killed = std::process::Command::new("/usr/bin/killall")
        .arg("ptpcamerad")
        .output()
        .is_ok_and(|o| o.status.success());
    if killed {
        tracing::info!("ptpcamerad teneva la fotocamera: terminato, riprovo");
        std::thread::sleep(Duration::from_millis(500));
    }
    killed
}

#[cfg(not(target_os = "macos"))]
fn release_from_ptpcamerad() -> bool {
    false
}

pub struct UsbTransport {
    handle: rusb::DeviceHandle<GlobalContext>,
    device: UsbDevice,
    transaction: u32,
    session_open: bool,
    /// Attesa massima della risposta: breve per OpenSession, lunga poi.
    response_timeout: Duration,
}

impl UsbTransport {
    pub fn open(device: &UsbDevice) -> PtpResult<Self> {
        let handle = Self::claim(device).or_else(|error| match error {
            PtpError::Busy if release_from_ptpcamerad() => Self::claim(device),
            other => Err(other),
        })?;
        let mut transport = Self {
            handle,
            device: device.clone(),
            transaction: 0,
            session_open: false,
            response_timeout: SESSION_TIMEOUT,
        };
        // Subito dopo una sessione precedente (es. appena finita una conversione) la
        // fotocamera a volte non risponde a OpenSession: si azzera il trasporto con il
        // Device Reset della classe Still Image e si riprova.
        let opened = match transport.open_session() {
            Err(PtpError::Timeout(_)) | Err(PtpError::Protocol(_)) => {
                tracing::info!(
                    "OpenSession senza risposta: reset del dispositivo e nuovo tentativo"
                );
                transport.reset();
                transport.open_session()
            }
            other => other,
        };
        transport.response_timeout = DATA_TIMEOUT;
        opened?;
        Ok(transport)
    }

    /// Device Reset (richiesta di classe 0x66) e sblocco degli endpoint.
    fn reset(&self) {
        let _ = self.handle.write_control(
            0x21, // host → interfaccia, classe
            0x66,
            0,
            self.device.interface as u16,
            &[],
            COMMAND_TIMEOUT,
        );
        let _ = self.handle.clear_halt(self.device.ep_in);
        let _ = self.handle.clear_halt(self.device.ep_out);
        // Scarta eventuali dati rimasti sull'endpoint IN.
        let mut buf = vec![0u8; CHUNK];
        while matches!(
            self.handle
                .read_bulk(self.device.ep_in, &mut buf, Duration::from_millis(200)),
            Ok(n) if n > 0
        ) {}
        std::thread::sleep(Duration::from_millis(300));
    }

    fn claim(device: &UsbDevice) -> PtpResult<rusb::DeviceHandle<GlobalContext>> {
        let usb = rusb::devices()
            .map_err(|e| usb_error(e, "elenco USB"))?
            .iter()
            .find(|d| d.bus_number() == device.bus && d.address() == device.address)
            .ok_or(PtpError::Disconnected)?;
        let handle = usb.open().map_err(|e| usb_error(e, "apertura USB"))?;
        // Su Linux un driver del kernel può tenere l'interfaccia; su macOS non serve.
        let _ = handle.set_auto_detach_kernel_driver(true);
        handle
            .claim_interface(device.interface)
            .map_err(|e| usb_error(e, "claim dell'interfaccia PTP"))?;
        if device.setting != 0 {
            handle
                .set_alternate_setting(device.interface, device.setting)
                .map_err(|e| usb_error(e, "alternate setting"))?;
        }
        // Un trasferimento interrotto da una sessione precedente può lasciare gli
        // endpoint in stallo.
        let _ = handle.clear_halt(device.ep_in);
        let _ = handle.clear_halt(device.ep_out);
        Ok(handle)
    }

    pub fn device(&self) -> &UsbDevice {
        &self.device
    }

    fn open_session(&mut self) -> PtpResult<()> {
        // OpenSession usa la transazione 0; le successive partono da 1.
        self.transaction = 0;
        let response = self.transact(op::OPEN_SESSION, &[1], DataPhase::None)?;
        match response.code {
            rc::OK => {}
            rc::SESSION_ALREADY_OPEN => {
                // Una sessione rimasta aperta (es. app chiusa male): la si chiude e
                // si riapre per azzerare gli identificativi di transazione.
                let _ = self.transact(op::CLOSE_SESSION, &[], DataPhase::None);
                self.transaction = 0;
                let retry = self.transact(op::OPEN_SESSION, &[1], DataPhase::None)?;
                if !retry.is_ok() && retry.code != rc::SESSION_ALREADY_OPEN {
                    return Err(PtpError::Response {
                        op: op::OPEN_SESSION,
                        code: retry.code,
                    });
                }
            }
            code => {
                return Err(PtpError::Response {
                    op: op::OPEN_SESSION,
                    code,
                })
            }
        }
        self.session_open = true;
        Ok(())
    }

    fn container(kind: u16, code: u16, transaction: u32, payload_len: usize) -> Vec<u8> {
        let mut out = Vec::with_capacity(HEADER_LEN + payload_len.min(CHUNK));
        out.extend_from_slice(&((HEADER_LEN + payload_len) as u32).to_le_bytes());
        out.extend_from_slice(&kind.to_le_bytes());
        out.extend_from_slice(&code.to_le_bytes());
        out.extend_from_slice(&transaction.to_le_bytes());
        out
    }

    fn write_all(&self, bytes: &[u8], timeout: Duration, context: &str) -> PtpResult<()> {
        let mut sent = 0;
        while sent < bytes.len() {
            let end = (sent + CHUNK).min(bytes.len());
            let n = self
                .handle
                .write_bulk(self.device.ep_out, &bytes[sent..end], timeout)
                .map_err(|e| usb_error(e, context))?;
            if n == 0 {
                return Err(PtpError::Protocol(format!("{context}: scrittura vuota")));
            }
            sent += n;
        }
        Ok(())
    }

    fn send_command(&self, op: u16, params: &[u32], transaction: u32) -> PtpResult<()> {
        if params.len() > 5 {
            return Err(PtpError::Protocol(format!(
                "troppi parametri per 0x{op:04X}"
            )));
        }
        let mut command = Self::container(CONTAINER_COMMAND, op, transaction, params.len() * 4);
        for p in params {
            command.extend_from_slice(&p.to_le_bytes());
        }
        self.write_all(&command, COMMAND_TIMEOUT, "invio comando PTP")
    }

    fn send_data(&self, op: u16, transaction: u32, payload: &[u8]) -> PtpResult<()> {
        let total = HEADER_LEN + payload.len();
        // Il primo pacchetto porta l'intestazione e l'inizio del payload: alcune
        // fotocamere non accettano l'intestazione da sola.
        let first = payload.len().min(CHUNK - HEADER_LEN);
        let mut head = Self::container(CONTAINER_DATA, op, transaction, payload.len());
        head.extend_from_slice(&payload[..first]);
        self.write_all(&head, DATA_TIMEOUT, "invio dati PTP")?;
        self.write_all(&payload[first..], DATA_TIMEOUT, "invio dati PTP")?;
        if total.is_multiple_of(self.device.max_packet_out) {
            // Pacchetto vuoto: segnala la fine di un trasferimento multiplo del
            // pacchetto massimo.
            self.handle
                .write_bulk(self.device.ep_out, &[], DATA_TIMEOUT)
                .map_err(|e| usb_error(e, "invio ZLP"))?;
        }
        Ok(())
    }

    /// Legge un container intero (intestazione + payload).
    fn read_container(&self, timeout: Duration) -> PtpResult<(u16, u16, u32, Vec<u8>)> {
        let mut buf = vec![0u8; CHUNK];
        let n = loop {
            let n = self
                .handle
                .read_bulk(self.device.ep_in, &mut buf, timeout)
                .map_err(|e| usb_error(e, "lettura PTP"))?;
            // Un pacchetto vuoto residuo (ZLP) di un trasferimento precedente.
            if n > 0 {
                break n;
            }
        };
        if n < HEADER_LEN {
            return Err(PtpError::Protocol(format!("container corto ({n} byte)")));
        }
        let length = u32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]]) as usize;
        let kind = u16::from_le_bytes([buf[4], buf[5]]);
        let code = u16::from_le_bytes([buf[6], buf[7]]);
        let transaction = u32::from_le_bytes([buf[8], buf[9], buf[10], buf[11]]);
        if length < HEADER_LEN {
            return Err(PtpError::Protocol(format!("lunghezza container {length}")));
        }
        let mut payload = Vec::with_capacity(length - HEADER_LEN);
        payload.extend_from_slice(&buf[HEADER_LEN..n.min(length)]);
        while payload.len() < length - HEADER_LEN {
            let n = self
                .handle
                .read_bulk(self.device.ep_in, &mut buf, timeout)
                .map_err(|e| usb_error(e, "lettura dati PTP"))?;
            if n == 0 {
                return Err(PtpError::Protocol(format!(
                    "dati troncati: {} di {} byte",
                    payload.len(),
                    length - HEADER_LEN
                )));
            }
            let want = length - HEADER_LEN - payload.len();
            payload.extend_from_slice(&buf[..n.min(want)]);
        }
        Ok((kind, code, transaction, payload))
    }

    fn read_response(&self, transaction: u32, mut data: Vec<u8>) -> PtpResult<Response> {
        loop {
            let (kind, code, id, payload) = self.read_container(self.response_timeout)?;
            match kind {
                CONTAINER_DATA => data = payload,
                CONTAINER_RESPONSE => {
                    if id != transaction {
                        // Risposta di una transazione abbandonata: la si scarta.
                        if trace_enabled() {
                            tracing::trace!("[usb] risposta orfana {id} (attesa {transaction})");
                        }
                        continue;
                    }
                    let params = payload
                        .as_chunks::<4>()
                        .0
                        .iter()
                        .map(|c| u32::from_le_bytes(*c))
                        .collect();
                    return Ok(Response { code, params, data });
                }
                other => {
                    return Err(PtpError::Protocol(format!(
                        "container inatteso di tipo {other}"
                    )))
                }
            }
        }
    }

    fn transact(&mut self, op: u16, params: &[u32], data: DataPhase<'_>) -> PtpResult<Response> {
        let transaction = self.transaction;
        self.transaction = self.transaction.wrapping_add(1);
        self.send_command(op, params, transaction)?;
        match data {
            DataPhase::None | DataPhase::Read => self.read_response(transaction, Vec::new()),
            DataPhase::Write(payload) => {
                self.send_data(op, transaction, payload)?;
                self.read_response(transaction, Vec::new())
            }
        }
    }
}

impl PtpTransport for UsbTransport {
    fn execute(&mut self, op: u16, params: &[u32], data: DataPhase<'_>) -> PtpResult<Response> {
        let trace = trace_enabled();
        let started = std::time::Instant::now();
        if trace {
            let phase = match &data {
                DataPhase::None => "none".to_string(),
                DataPhase::Read => "read".to_string(),
                DataPhase::Write(p) => format!("write {} B", p.len()),
            };
            tracing::trace!("[usb] -> {op:04X} {params:X?} ({phase})");
        }
        let result = self.transact(op, params, data);
        if trace {
            let ms = started.elapsed().as_millis();
            match &result {
                Ok(r) => tracing::trace!(
                    "[usb] <- {:04X} {:X?} data {} B ({ms} ms)",
                    r.code,
                    r.params,
                    r.data.len()
                ),
                Err(e) => tracing::trace!("[usb] <- errore: {e} ({ms} ms)"),
            }
        }
        result
    }
}

impl Drop for UsbTransport {
    fn drop(&mut self) {
        if self.session_open {
            let _ = self.transact(op::CLOSE_SESSION, &[], DataPhase::None);
        }
        let _ = self.handle.release_interface(self.device.interface);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_container_layout() {
        let mut c = UsbTransport::container(CONTAINER_COMMAND, 0x1002, 7, 4);
        c.extend_from_slice(&1u32.to_le_bytes());
        assert_eq!(c, [16, 0, 0, 0, 1, 0, 0x02, 0x10, 7, 0, 0, 0, 1, 0, 0, 0]);
    }

    /// Prova con la fotocamera reale: `cargo test -p pc-raw-review usb::tests::real -- --ignored --nocapture`
    #[test]
    #[ignore = "richiede una Fujifilm collegata in USB RAW CONV."]
    fn real_device_info() {
        let device = find_fujifilm()
            .unwrap()
            .expect("nessuna Fujifilm sul bus USB");
        println!("trovata: {} ({device:?})", device.friendly_name());
        let transport = UsbTransport::open(&device).unwrap();
        let mut camera = crate::camera::fuji::FujiCamera::new(transport);
        let info = camera.device_info().unwrap();
        println!(
            "{} {} fw {}",
            info.manufacturer, info.model, info.device_version
        );
        let mode = camera.get_prop(crate::camera::ptp::prop::USB_MODE).unwrap();
        println!("USB mode: {mode:?}");
        let select = crate::camera::ptp::prop::CUSTOM_SETTING_SELECT;
        let before = camera.get_prop(select).unwrap();
        let banks = camera.read_banks().unwrap();
        let names: Vec<_> = banks
            .iter()
            .map(|b| format!("C{} {}", b.index, b.name))
            .collect();
        println!("banchi: {names:?}");
        assert_eq!(
            camera.get_prop(select).unwrap(),
            before,
            "selezione ripristinata"
        );
    }

    /// Conversione reale non distruttiva: carica `PHOTOCAT_TEST_RAF`, converte col profilo del
    /// RAF stesso (nessuna impostazione della fotocamera cambia) e scrive il JPEG in
    /// `PHOTOCAT_TEST_OUT`.
    #[test]
    #[ignore = "richiede una Fujifilm collegata in USB RAW CONV. e PHOTOCAT_TEST_RAF"]
    fn real_conversion() {
        let raf = std::fs::read(std::env::var("PHOTOCAT_TEST_RAF").unwrap()).unwrap();
        let out = std::env::var("PHOTOCAT_TEST_OUT").unwrap();
        let device = find_fujifilm()
            .unwrap()
            .expect("nessuna Fujifilm sul bus USB");
        let mut camera = crate::camera::fuji::FujiCamera::new(UsbTransport::open(&device).unwrap());
        let started = std::time::Instant::now();
        camera.upload_raf(&raf).unwrap();
        let uploaded = started.elapsed();
        let profile = camera.read_profile().unwrap();
        let jpeg = camera.convert(&profile).unwrap();
        println!(
            "RAF {} MB caricato in {:?}, JPEG {} KB in {:?} totali",
            raf.len() / 1_000_000,
            uploaded,
            jpeg.len() / 1000,
            started.elapsed()
        );
        assert!(camera.object_handles().unwrap().is_empty());
        std::fs::write(out, jpeg).unwrap();
    }
}
