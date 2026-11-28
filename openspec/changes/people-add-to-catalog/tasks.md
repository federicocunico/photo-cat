# Tasks

D = `design.md`. Issue #69. Build con `CARGO_BUILD_JOBS` ≤ 4 e `CARGO_PROFILE_DEV_DEBUG=0`, un solo processo cargo alla volta.

## 1. Backend

- [x] 1.1 `FaceSelectionMedia.missing_ids` riempito da `face_selection_media`, nello stesso ordine di `missing`. Estendere il test `face_selection_media_dedupes_photos_and_splits_missing` (`crates/pc-store/tests/people.rs`) con gli id delle mancanti. Binding rigenerati, con `missingIds` in `bindings.ts` (D1)

## 2. Scelta del catalogo

- [x] 2.1 Estrarre da `GridContextMenu` le opzioni dei cataloghi manuali e la creazione di un nuovo catalogo in `useCatalogChoice`. Aggiungere `AddToCatalogDialog` (ricerca, "Nuovo catalogo…", errore del nome) e lasciare invariato il sottomenu della Libreria. Verificare che `GridContextMenu.test.tsx` passi senza modifiche e aggiungere vitest del dialogo: scelta di un catalogo esistente, nuovo catalogo, nome duplicato (D3)

## 3. Persone

- [x] 3.1 `resolveMediaIds` in `FaceGrid`: per volti espliciti `distinctByMedia`, per selezione per filtro `faceSelectionMedia` con `present` + `missingIds`. Verificare con vitest: 4 volti di 3 foto danno 3 id, la selezione per filtro chiama il backend e include le mancanti (D2)
- [x] 3.2 Voce "Aggiungi a catalogo…" nel menu contestuale del volto e azione nella barra di selezione ("Altro"), che aprono `AddToCatalogDialog` e avviano `add_catalog` con il conteggio delle foto. Chiavi i18n it/en. Verificare con vitest gli scenari "Volti selezionati in un catalogo", "Tutti i volti di una persona", "Volto non selezionato", "Nuovo catalogo dai volti" e "Foto mancante aggiunta al catalogo", con l'azione `add_catalog` sul target per id e l'avviso annullabile (D2, D4)

## 4. Verifica

- [ ] 4.1 `make test` in locale, lint UI a parte, `make test-linux` in Docker
- [ ] 4.2 Prova sull'app reale (per l'utente): in Persone selezionare alcuni volti di una persona, aggiungerli a un catalogo nuovo, controllarne il conteggio nella Libreria e annullare

## Workflow follow-up

- Chiudere la issue #69 al rilascio. Indicare come aggiungere tutte le foto di una persona: Ctrl+A sui suoi volti, poi "Aggiungi a catalogo…".
