# Spec Delta

## MODIFIED Requirements

### Requirement: Dal volto alla foto
Il clic destro su un volto nella griglia di Persone SHALL aprire un menu che agisce sulla selezione corrente (o sul solo volto se non selezionato) con "Apri la foto", "Mostra in Libreria", "Apri con ▸", "Mostra nella cartella" e "Aggiungi a catalogo…", oltre alle azioni sui volti già disponibili; "Aggiungi a catalogo…" SHALL essere anche nella barra di selezione dei volti e aggiungere a un catalogo manuale, esistente o nuovo, le foto distinte dei volti, in modo annullabile. Il doppio clic e Invio su un volto SHALL aprire la foto nel visore. Il menu SHALL essere accessibile da tastiera.

#### Scenario: Apri la foto
- **WHEN** l'utente fa clic destro su un volto di "Giulia" e sceglie "Apri la foto"
- **THEN** si apre nel visore la foto da cui è preso il volto, con il riquadro del volto evidenziato

#### Scenario: Mostra in Libreria
- **WHEN** l'utente sceglie "Mostra in Libreria" su un volto
- **THEN** si apre la Libreria nella cartella della foto, con la foto selezionata e portata in vista

#### Scenario: Apri con un editor esterno su più volti
- **WHEN** l'utente seleziona 4 volti di 3 foto diverse e sceglie "Apri con ▸ Photoshop"
- **THEN** le 3 foto, ciascuna una sola volta, vengono passate a Photoshop

#### Scenario: Doppio clic
- **WHEN** l'utente fa doppio clic su un volto
- **THEN** la foto si apre nel visore e chiudendolo si torna alla stessa posizione della griglia dei volti

#### Scenario: Foto mancante sul disco
- **WHEN** la foto del volto è segnata mancante e l'utente sceglie "Apri con ▸"
- **THEN** compare un avviso che il file non è disponibile, con il percorso, e nessuna applicazione viene avviata

#### Scenario: Volti selezionati in un catalogo
- **WHEN** l'utente seleziona 4 volti di 3 foto diverse, fa clic destro su uno di essi, sceglie "Aggiungi a catalogo…" e poi il catalogo manuale "Famiglia"
- **THEN** le 3 foto, ciascuna una sola volta, sono nel catalogo "Famiglia" e l'avviso indica "3 foto aggiunte a «Famiglia»" con "Annulla operazione"

#### Scenario: Tutti i volti di una persona
- **WHEN** la persona "Giulia" ha 400 volti in 350 foto, la griglia ne ha caricati 120, l'utente preme Ctrl+A e sceglie "Aggiungi a catalogo…" dalla barra di selezione
- **THEN** tutte le 350 foto sono aggiunte al catalogo scelto

#### Scenario: Volto non selezionato
- **WHEN** sono selezionati 5 volti e l'utente fa clic destro su un altro volto e sceglie "Aggiungi a catalogo…"
- **THEN** al catalogo si aggiunge solo la foto del volto cliccato

#### Scenario: Nuovo catalogo dai volti
- **WHEN** l'utente sceglie "Aggiungi a catalogo…", poi "Nuovo catalogo…" e scrive "Praga 1976"
- **THEN** il catalogo manuale "Praga 1976" viene creato e contiene le foto dei volti selezionati

#### Scenario: Annulla l'aggiunta
- **WHEN** subito dopo l'aggiunta l'utente sceglie "Annulla operazione"
- **THEN** le foto aggiunte non sono più nel catalogo e quelle che c'erano già prima restano

#### Scenario: Foto mancante aggiunta al catalogo
- **WHEN** uno dei volti selezionati è di una foto segnata mancante sul disco e l'utente la aggiunge a un catalogo
- **THEN** anche quella foto entra nel catalogo, come dalla Libreria
