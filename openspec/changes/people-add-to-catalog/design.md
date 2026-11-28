# Design

## Context

- La griglia dei volti (`modules/people/FaceGrid.tsx`) ha due tipi di selezione:
  - esplicita, con id di volti tutti caricati;
  - per filtro (`scope`, `maxId`, `except`), dopo "Seleziona tutto" e oltre i volti caricati.
- "Apri con" e "Mostra nella cartella" risolvono già i volti in foto distinte:
  - con la selezione esplicita, in UI: `distinctByMedia` sui `FaceView` caricati;
  - con la selezione per filtro, nel backend: `face_selection_media`, che restituisce gli id delle foto presenti e solo i *percorsi* di quelle mancanti.
- La Libreria aggiunge a un catalogo con il job bulk `add_catalog` su un `Target` (`useAddToCatalog`, `useBulkJob`). Il job è annullabile, perché l'annullamento ripristina lo stato precedente dell'appartenenza al catalogo, e l'esito compare in un avviso.
- La scelta del catalogo esiste oggi solo dentro `GridContextMenu`, che ha un menu suo: `SearchPicker` sui cataloghi manuali, "Nuovo catalogo…", poi `saveCatalog` e `add_catalog`. Persone usa invece il `ContextMenu` generico con `MenuItem`, che non può contenere un campo di ricerca.

## Goals / Non-Goals

**Goals:**
- Dai volti selezionati al catalogo con le stesse regole di destinazione dei volti già usate da "Apri con".
- Lo stesso job, lo stesso esito e lo stesso annullamento della Libreria.

**Non-Goals:**
- "Aggiungi a catalogo" dall'elenco delle persone, cioè con una o più persone selezionate nella colonna di sinistra. Lo stesso risultato si ottiene aprendo la persona, premendo Ctrl+A e usando la nuova voce. Se servirà, sarà una change a parte.
- La voce "Modifica › Aggiungi a un catalogo…" del menu dell'applicazione: resta legata alla selezione della Libreria.
- Esclusione da un catalogo o altre azioni bulk sulle foto da Persone.

## Decisions

### D1. Foto della selezione: `missing_ids` in `face_selection_media`

`FaceSelectionMedia` riceve il campo `missing_ids: Vec<i64>`, parallelo a `missing`. La query già legge `mi.id` e lo stato, quindi basta salvare anche l'id delle mancanti. Le foto del catalogo diventano `present ∪ missing_ids`, nell'ordine del backend.

Gli usi attuali (`openResolved`) non cambiano.

Alternativa scartata: un comando nuovo `face_selection_media_ids`. Duplicherebbe la stessa query per un solo campo in più.

### D2. Risoluzione in UI, come "Apri con"

Una funzione `resolveMediaIds()` nella griglia:
- se il menu agisce su volti espliciti (volto non selezionato, o selezione esplicita), usa `distinctByMedia(faces).map(f => f.mediaId)`;
- se la selezione è per filtro, chiama `faceSelectionMedia(filter, maxId, except)` e usa `present` più `missing_ids`.

La barra di selezione usa la stessa funzione sulla selezione corrente. Il `Target` del job è `{ kind: "ids", ids }`. I volti diventano foto prima del job, così il job non dipende dallo stato della griglia: è lo stesso principio della Libreria, dove "Risultati cambiati dopo la selezione" si applica solo a ciò che era selezionato.

### D3. Dialogo di scelta del catalogo condiviso

La logica del sottomenu della Libreria diventa un componente in `modules/library`, `AddToCatalogDialog`:
- elenco dei cataloghi manuali con `SearchPicker`;
- "Nuovo catalogo…" con campo nome ed errore;
- `onPick(id, name)`.

`GridContextMenu` continua a mostrare il proprio sottomenu, ma usa le stesse parti: opzioni, creazione e gestione dell'errore, in un hook `useCatalogChoice`. Persone apre il dialogo dalla voce "Aggiungi a catalogo…".

Alternativa scartata: un sottomenu `MenuItem` con i cataloghi elencati. Con molti cataloghi non si può cercare, e "Nuovo catalogo…" richiede comunque un dialogo.

### D4. Esito

`useAddToCatalog(target, count, catalog, name)` con `count` uguale al numero di *foto*, non di volti: l'avviso dice "3 foto aggiunte a «Famiglia»". Il messaggio usa la chiave esistente `selection.done.add_catalog`.

Dopo il job `useBulkJob` invalida già `catalogs` e `library`; i conteggi dei cataloghi nella barra laterale si aggiornano da soli.

## Risks / Trade-offs

- [Una selezione per filtro molto ampia produce un `Target` per id grande, per esempio 50.000 foto] → È lo stesso ordine di grandezza che `faceSelectionMedia` gestisce già per "Apri con". Il job bulk elabora gli id a blocchi.
- [Le foto mancanti entrano nel catalogo] → È il comportamento della Libreria, dove un catalogo può contenere foto mancanti. Lo scenario lo rende esplicito.
- [`useAddToCatalog` vive in `modules/library`] → Persone lo importa come già fa con `useOpenWith`. Non serve spostarlo.
