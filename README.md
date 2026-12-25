# Windows 11 Auto Setup (Rust + GUI)

Un singolo eseguibile nativo per **Windows 10 / Windows 11** scritto in **Rust** con interfaccia grafica (`egui`), progettato per automatizzare completamente la configurazione post-installazione.

## ✨ Funzionalità incluse
* **🎨 Sfondo & Lockscreen** — Imposta un'immagine personalizzata (incorporata nell'eseguibile) per desktop e schermata di blocco, disabilitando Windows Spotlight.
* **🌑 Tema Scuro** — Attiva la Dark Mode per app e interfaccia di sistema.
* **🖱️ Menu Contestuale Classico** — Ripristina il menu completo del tasto destro su Windows 11.
* **📂 Estensioni File & Menu Extra** — Rende visibili le estensioni dei file e aggiunge *Copia in* / *Sposta in* al menu contestuale.
* **🔒 Disabilitazione UAC** — Rimuove le richieste di conferma del Controllo Account Utente.
* **⚡ Risparmio Energetico & Boot** — Disattiva standby, spegnimento monitor e disco; imposta il timeout di avvio a 3 secondi.
* **🔍 Ricerca Pulita** — Disabilita l'integrazione di Bing e Cortana nella ricerca di Windows.
* **🛡️ Security Health** — Ripristina l'icona di Sicurezza di Windows nella barra delle applicazioni.
* **🍫 Installazione App (Chocolatey)** — Installa automaticamente:
  * Google Chrome, Firefox
  * VLC, K-Lite Codec Pack Mega
  * 7-Zip, Everything, TeraCopy
  * Adobe Reader, HWiNFO, Java Runtime
* **📦 Office 2024** — Scarica e avvia l'installer ufficiale Microsoft (Italiano, x64).
* **🔄 Ciclo Windows Update Automatico** — Installa tutti gli aggiornamenti, riavvia il PC se necessario e riprende automaticamente tramite Attività Pianificata (`SetupWindowsUpdate`) fino al completamento.

## 🚀 Utilizzo su Windows
1. Scarica il file `windows-auto-setup-gui.exe` dalla sezione **Releases** (o compilalo dal sorgente).
2. Eseguilo con doppio clic (richiede automaticamente i privilegi di **Amministratore**).
3. Seleziona le operazioni desiderate e clicca su **Avvia Configurazione**.

## 🛠️ Compilazione da Linux (Cross-Compile)
```bash
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu
```
