# Studio

Un'app desktop Windows per studiare i pezzi a orecchio. Apri un file oppure copia un link YouTube e premi **Incolla link YouTube**. Puoi rallentare al 50% mantenendo la tonalità, ripetere una frase e ascoltare gli strumenti separati.

## Installazione

1. Scarica [Studio-Windows.zip](https://github.com/fedelebrian94/studio/releases/latest/download/Studio-Windows.zip).
2. Estrai **tutto** lo ZIP in una cartella.
3. Apri **1 - Installa Studio.exe** con Internet e attendi la conferma. Serve solo al primo utilizzo.
4. Per aprire il programma usa **2 - Avvia Studio.exe**.

Tieni la cartella **Dati** accanto ai due EXE. Il setup prepara automaticamente Python, le librerie audio e il modello per gli stem nelle cartelle del tuo utente. Richiede diversi minuti e alcuni GB liberi. La GPU NVIDIA viene usata quando compatibile, altrimenti Studio usa la CPU. Per installare su un altro PC basta passare lo ZIP.

Il pacchetto è per **Windows 10/11 a 64 bit**. Gli strumenti per YouTube sono inclusi. Dopo il setup puoi lavorare sui file locali anche offline. Per importare da YouTube serve Internet e il video deve essere disponibile.

## Comandi essenziali

- **Apri un pezzo** trascinandolo nella finestra oppure dal menu File.
- **YouTube** copia il link e premi Incolla link YouTube. L'audio si carica direttamente nella timeline.
- **Spazio** avvia dal punto scelto, ferma e riparte dallo stesso punto.
- **Loop** trascina sull'onda grande per selezionare la frase, poi premi Spazio.
- **50% / 75% / 100%** cambiano la velocità mantenendo la tonalità. La trasposizione è in Accordatura, volume ed effetti.
- **Panoramica piccola** trascina verticalmente per lo zoom e orizzontalmente per spostare la parte visibile. Puoi combinare i due movimenti.
- **Segui cursore** mantiene la testina al centro e fa scorrere l'onda. Trascinando la panoramica torni alla navigazione manuale.
- **Genera stem** separa voce, batteria, basso, chitarra, piano e altro. Puoi continuare ad ascoltare l'originale durante il processo, poi selezionare più strumenti insieme anche al 50%.
- **Chiaro / Scuro** cambiano il tema.

## Salvare il lavoro

**File → Salva progetto** conserva audio, stem, marker, loop e impostazioni. Per spostare il progetto tieni insieme il file JSON e la cartella `.media`.

Audio YouTube e stem temporanei vengono eliminati alla chiusura. Salva il progetto per conservarli. Python, librerie e modello rimangono installati per gli utilizzi successivi. Aprendo un nuovo brano con marker o stem già presenti, Studio chiede se salvare la sessione corrente.

## Aggiornamenti

Scarica il nuovo ZIP ed estrailo in una nuova cartella. Avvia il nuovo **2 - Avvia Studio.exe**. Il runtime già installato viene riutilizzato. Se compare la richiesta di installazione, esegui il nuovo **1 - Installa Studio.exe**.

## Per compilare dai sorgenti

Installa Rust con toolchain Windows GNU e un linker MinGW compatibile, poi esegui `cargo build --release --bin transcribe-player`. Font e Rubber Band sono inclusi. La configurazione e gli strumenti del pacchetto Windows sono in `distribution/`.

Per generare gli stem da una build manuale imposta `STUDIO_STEM_PYTHON` sul Python con Demucs installato e `STUDIO_STEM_DEVICE` su `cpu` oppure `cuda`. Per YouTube metti `yt-dlp.exe` e `node.exe` in `tools/` accanto all'eseguibile.

Le licenze delle dipendenze accompagnano i relativi file. Rubber Band è in `vendor/rubberband/COPYING`, il font in `assets/fonts/OFL.txt`.
