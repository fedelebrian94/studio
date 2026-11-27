# Studio

App desktop Windows per studiare musica con loop, marker, rallentamento a tonalità costante e ascolto di più stem insieme.

## Compilazione

Installare Rust con toolchain Windows GNU, quindi eseguire `cargo build --release`. Font e libreria Rubber Band sono inclusi.

La generazione degli stem richiede Python, Demucs e PyTorch. Configurare `STUDIO_STEM_PYTHON` con il percorso di Python e `STUDIO_STEM_DEVICE` con `cpu` oppure `cuda`.

Rubber Band è distribuito con la propria licenza in `vendor/rubberband/COPYING`. La licenza del font è in `assets/fonts/OFL.txt`.
