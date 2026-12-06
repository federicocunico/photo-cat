# Design

## Context

- `FujiCamera` (`camera/fuji.rs`) usa un `PtpTransport` astratto: `execute(op, params, data)` restituisce codice di risposta, parametri e dati. Il flusso di conversione non dipende dal sistema operativo.
- Su Windows `WpdTransport` delega a WPD, che apre la sessione PTP e incapsula i container.
- Su macOS non c'è un equivalente che lasci passare le operazioni vendor Fujifilm (0x900C, 0x900D) senza un'app sandboxata e senza ImageCaptureCore. Un trasporto USB diretto è più semplice e uguale al protocollo che la fotocamera parla davvero.

## Goals / Non-Goals

**Goals:**
- Conversione dalla fotocamera su macOS con lo stesso flusso, gli stessi errori e la stessa diagnostica di Windows.
- Nessuna modifica al comportamento su Windows.

**Non-Goals:**
- Il trasporto reale su Linux. `usb.rs` funzionerebbe anche lì, ma servono le regole udev per i permessi: sarà una change a parte.
- ImageCaptureCore (`ICCameraDevice.requestSendPTPCommand`).

## Decisions

### D1. PTP su USB con `rusb` vendored

Si usa il protocollo bulk-only della classe Still Image: container di comando, poi un container dati opzionale nei due versi, poi il container di risposta.
- Le scritture vanno a pezzi da 1 MB. L'intestazione dei dati viaggia nello stesso pacchetto dell'inizio del payload.
- Se la lunghezza totale è multipla del pacchetto massimo si invia uno ZLP.
- `rusb` con `vendored` compila libusb dal sorgente, quindi non serve Homebrew né sulla macchina di build né su quella dell'utente.

*Alternativa scartata:* ImageCaptureCore. È l'API di Apple e coesiste con `ptpcamerad`. Però richiede binding Objective-C, un run loop e la gestione della sessione da parte del framework, per un vantaggio limitato allo scenario "Foto aperto".

### D2. Sessione

`OpenSession` usa la transazione 0 e la sessione 1. Se la risposta è `SessionAlreadyOpen`, la sessione si chiude e si riapre per azzerare le transazioni. Al `Drop` si inviano `CloseSession` e il rilascio dell'interfaccia.

Dopo una conversione appena conclusa, la fotocamera a volte ignora `OpenSession`: lo si è visto in 2 aperture su 8 con la X-T5. Per questo `OpenSession` ha un timeout breve (3 s). In caso di timeout si fanno un Device Reset (richiesta di classe 0x66), lo sblocco degli endpoint e lo svuotamento dell'endpoint IN, poi un secondo tentativo. Le altre operazioni aspettano la risposta fino a 30 s.

### D3. `ptpcamerad`

Se il claim dell'interfaccia fallisce con Access o Busy, si esegue `killall ptpcamerad` e si riprova una volta. È un agente dell'utente che launchd riavvia a richiesta, quindi terminarlo non richiede privilegi e non rompe Foto. Se il secondo claim fallisce, l'errore è `PtpError::Busy` con il suggerimento per macOS.

### D4. Backend

`CameraBackend::Real` esiste con `cfg(any(windows, target_os = "macos"))`. `open_real` e `find_device` hanno una variante per piattaforma. `running_conflicts` su macOS legge `ps -axco command` e usa lo stesso `find_conflicts` di Windows.

## Risks / Trade-offs

- **[Rischio]** Il trasporto non si può provare in CI. → Due test `#[ignore]` con la fotocamera reale (`usb::tests::real_device_info`, `usb::tests::real_conversion`). La prova manuale con la X-T5 è nei task.
- **[Trade-off]** Terminare `ptpcamerad` interrompe un'eventuale importazione in corso in Foto. È accettato: succede solo quando l'utente avvia lo sviluppo e la fotocamera è in USB RAW CONV., una modalità in cui Foto non importa.
