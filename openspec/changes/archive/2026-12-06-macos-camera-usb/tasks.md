# Tasks

D = `design.md`.

## 1. Trasporto

- [x] 1.1 `camera/usb.rs`: ricerca della fotocamera Fujifilm (VID 0x04CB, interfaccia con bulk IN/OUT, preferita la classe 6), claim, container PTP, sessione con Device Reset di ripiego. Dipendenza `rusb` vendored solo su macOS. Test del layout del container (D1, D2)
- [x] 1.2 Claim che termina `ptpcamerad` e riprova una volta; suggerimento di `PtpError::Busy` per macOS (D3)

## 2. Backend

- [x] 2.1 `CameraBackend::Real`, `open_real`, `find_device` e `running_conflicts` su macOS; `UNAVAILABLE_MESSAGE` "Disponibile solo su Windows e macOS"; test del servizio con la costante (D4)

## 3. Verifica

- [x] 3.1 `cargo test`, `cargo clippy -D warnings` e `cargo fmt` di `pc-raw-review` su macOS arm64
- [x] 3.2 Prova manuale con la X-T5 (firmware 4.31) in USB RAW CONV.: info del dispositivo, modalità USB, lettura dei 7 banchi con la selezione ripristinata, 9 conversioni di RAF da 87 MB (circa 4,3 s ciascuna, JPEG 7728×5152), nessun oggetto rimasto sulla fotocamera, RAF originali invariati, 6 riaperture subito dopo una conversione (2 recuperate col Device Reset)
- [x] 3.3 Build su Windows (CI `windows-setup`) per confermare che il comportamento con WPD è invariato
- [x] 3.4 Licenze: libusb 1.0.27 (LGPL-2.1-or-later, collegata staticamente solo su macOS) in `assets/licenses/manual.json` con testo e `LIBUSB-BUILD.md`; sorgente in `assets/native-sources-macos/`, incluso solo nel bundle macOS; `third-party.json` rigenerato
