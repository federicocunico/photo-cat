# Proposal

## Why

Issue #69: in Persone l'utente seleziona uno o più volti e vuole mettere le relative fotografie in un catalogo specifico, per esempio tutte le foto in cui compare una persona. Oggi il menu di un volto porta alla foto ("Apri la foto", "Mostra in Libreria", "Apri con ▸", "Mostra nella cartella") ma non offre "Aggiungi a catalogo". L'unica strada è passare dalla Libreria con il filtro della persona, che si perde la selezione fatta sui volti.

## What Changes

- **"Aggiungi a catalogo…" dai volti**: il menu contestuale di un volto e il menu "Altro" della barra di selezione offrono "Aggiungi a catalogo…". L'azione vale in tutte le sezioni di Persone che mostrano la griglia dei volti.
  - Agisce sulla selezione corrente, oppure sul solo volto cliccato se non è selezionato. È il modello già usato dalle altre voci del menu.
  - Funziona anche con "Seleziona tutto" oltre i volti caricati.
- **Foto distinte**: al catalogo si aggiungono le foto dei volti, ciascuna una volta sola. Così 4 volti di 3 foto aggiungono 3 foto. Anche le foto segnate mancanti sul disco entrano nel catalogo, come dalla Libreria.
- **Scelta del catalogo**: un dialogo cerca tra i cataloghi manuali e offre "Nuovo catalogo…" per crearne uno e aggiungervi subito le foto.
- **Esito e annullamento**: l'avviso indica quante foto sono state aggiunte e a quale catalogo, e offre "Annulla operazione".

## Capabilities

### New Capabilities

### Modified Capabilities
- `face-recognition`: il requisito "Dal volto alla foto" aggiunge "Aggiungi a catalogo…" alle azioni sulle foto dei volti selezionati.

## Impact

- Backend:
  - `pc-store::people::face_selection_media` restituisce anche gli id delle foto mancanti (`missing_ids`), oltre ai percorsi, così una selezione per filtro si risolve in tutte le sue foto.
  - Comando Tauri invariato; binding rigenerati.
- UI:
  - `modules/people/FaceGrid.tsx`: voce di menu e azione della barra.
  - Un dialogo di scelta del catalogo condiviso, estratto dalla logica del sottomenu della griglia della Libreria (ricerca tra i cataloghi manuali e nuovo catalogo).
  - Riuso di `useAddToCatalog` / `useBulkJob` per il job `add_catalog` annullabile.
  - i18n.
- Test: Rust (`missing_ids` in `face_selection_media`) e vitest (menu su un volto, selezione esplicita, selezione per filtro, nuovo catalogo, foto distinte).
