# Proposal

## Why

Lo sviluppo dei RAF dalla fotocamera (Varianti RAW) funziona solo su Windows, perché l'unico trasporto reale è Windows Portable Devices. Su macOS il modulo offre solo il simulatore, quindi chi lavora su un Mac deve tornare a X RAW Studio o a un PC Windows per convertire con la fotocamera.

## What Changes

- **Trasporto PTP su USB per macOS**: un nuovo trasporto parla PTP direttamente sull'interfaccia USB Still Image della fotocamera. Usa libusb (`rusb`, compilata dal sorgente) e non richiede driver.
  - Apre la sessione PTP da sé, perché su macOS nessun driver lo fa come WPD.
  - Riprova dopo un Device Reset della classe Still Image se la fotocamera non risponde all'apertura.
- **Conflitto con `ptpcamerad`**: se il demone di sistema di Foto e Acquisizione Immagine tiene la fotocamera, lo si termina (launchd lo riavvia quando serve) e si riprova una volta. Se la fotocamera resta occupata, il messaggio indica di chiudere X RAW Studio, Foto e Acquisizione Immagine.
- **Disponibilità**: la fotocamera reale è il backend predefinito su Windows e su macOS. Su macOS il simulatore resta disponibile con `PHOTOCAT_FAKE_CAMERA=1`. Su Linux non cambia nulla: c'è solo il simulatore, e il motivo diventa "Disponibile solo su Windows e macOS".
- **Programmi in conflitto**: la diagnostica cerca X RAW Studio e gli altri programmi Fujifilm anche su macOS, con `ps`.

## Capabilities

### New Capabilities

### Modified Capabilities
- `camera-connection`: rilevamento, disponibilità per piattaforma e sessione esclusiva valgono anche su macOS.

## Impact

- `crates/pc-raw-review`:
  - `camera/usb.rs` (nuovo, `cfg(target_os = "macos")`);
  - `variants/diagnostics.rs`: `CameraBackend::Real` su Windows e macOS;
  - `camera/ptp.rs`: suggerimento per la fotocamera occupata su macOS.
  - Dipendenza `rusb` (feature `vendored`) solo su macOS.
- Windows: nessuna modifica al comportamento. Il codice WPD è invariato e tutte le modifiche sono dietro `cfg`.
- UI: invariata. La voce si attiva da sola perché il backend dichiara la fotocamera disponibile.
