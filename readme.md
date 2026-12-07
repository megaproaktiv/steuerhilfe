# Steuerhilfe

Eine kleine Desktop-App, mit der du deine Einkommensteuererklärung vorbereitest: alle Werte, Belege und Notizen an einem Ort, Jahr für Jahr. Die App läuft komplett auf deinem Rechner, ohne Konto und ohne Cloud.

![Steuerhilfe](shots/now.png)

> ## ⚠️ Keine Steuerberatung – Nutzung auf eigene Verantwortung
>
> Steuerhilfe ist ein privates Hilfsmittel zum Sammeln und Ordnen. Es ist **keine Steuerberatung**, ersetzt weder eine Steuerberaterin oder einen Steuerberater noch einen Lohnsteuerhilfeverein und übermittelt nichts an das Finanzamt.
>
> Formulare, Zeilennummern, Berechnungen und Erklärungstexte sind nach bestem Wissen aus öffentlichen Quellen zusammengestellt (Stand Steuerjahr 2025). Sie können unvollständig, veraltet oder falsch sein. Prüfe alle Angaben selbst, zum Beispiel mit den amtlichen Anleitungen oder in ELSTER.
>
> **Du benutzt die App auf eigene Faust und eigenes Risiko.** Es gibt keine Gewähr und keine Haftung für Richtigkeit, Vollständigkeit oder steuerliche Folgen.

## Funktionen

- **Blätter, Zeilen, Felder**: Die App bringt die wichtigsten Formulare mit: Hauptvordruck, Anlage Sonderausgaben, Haushaltsnahe Aufwendungen, Sonstiges, Vorsorgeaufwand, AV, S, N, KAP und V. Jedes Feld hat einen Namen, eine Beschreibung und eine Zeile.
- **Eingabe oder Berechnung**: Felder sind Text, Datum (TT.MM.JJJJ), Zahl oder Ankreuzfeld. Berechnete Felder bilden eine Summe aus anderen Feldern oder einen Prozentsatz eines Feldes, auf Wunsch mit Höchstbetrag.
- **Abhängigkeiten**: Bei jedem Feld steht, von welchen Feldern es abhängt und wo es verwendet wird.
- **Steuerjahre**: Die Werte gelten immer für ein Jahr. Ein neues Jahr kann Texte und Daten aus dem Vorjahr übernehmen.
- **Notizen, Erledigt und Merken**: Zu jedem Feld kannst du Notizen schreiben, es als erledigt abhaken oder mit einem Fähnchen merken. Alle gemerkten Felder stehen gesammelt unter „Gemerkt“.
- **Ausführliche Erklärungen**: Ein Klick auf das „i“ zeigt zu jedem Feld eine Erklärung mit Regeln, Beträgen, Tipps und Quellen.
- **Anlagen (PDF-Belege)**: Lege Belege wie Lohnsteuer-, Spenden- oder Bankbescheinigungen an, per Vorlage, über „PDF …“ oder indem du die PDF ins Fenster ziehst. Jede Anlage hat eigene Felder (Text, Betrag in €, Datum). Diese Felder kannst du ordnen und einem Steuerfeld zuordnen, das dann ihren Wert übernimmt. Zuordnungen und Anlagen lassen sich wieder lösen oder löschen.
- **Vorlagen und Ausgabe**: Jedes Blatt hat eine Markdown-Vorlage. Darin stehen Variablen wie `{{Feldname}}`, `{{Feldname:beschreibung}}`, `{{Feldname:notiz}}`, `{{Feldname:erklaerung}}`, `{{Jahr}}` und `{{Notizen}}`. Die Vorlage wird als fertige Übersicht angezeigt.
- **Stammdaten bearbeiten**: Blätter, Zeilen, Felder, Beschreibungen, Berechnungen und Erklärungstexte (Markdown) sind alle änderbar. Sie gelten für alle Jahre.
- **Suche**: Felder findest du schnell über Name oder Beschreibung.
- **Speichern**: Die App speichert automatisch. Über „Sichern …“ und „Laden …“ kannst du eine Kopie als JSON-Datei ablegen oder einlesen.

## Wo liegen meine Daten?

Nur auf deinem Rechner:

| System  | Datei |
|---------|-------|
| macOS   | `~/Library/Application Support/Steuerhilfe/steuerhilfe.json` |
| Windows | `%APPDATA%\Steuerhilfe\steuerhilfe.json` |
| Linux   | `~/.local/share/steuerhilfe/steuerhilfe.json` |

Die Datei enthält persönliche Steuerdaten. Bewahre Sicherungskopien sorgfältig auf und lade sie nirgendwo öffentlich hoch.

## Installation

Lade unter [Releases](https://github.com/megaproaktiv/steuerhilfe/releases) die Datei für dein System herunter:

- **macOS** (Apple Silicon und Intel): `steuerhilfe-macos.zip` entpacken und `Steuerhilfe.app` in den Programme-Ordner ziehen. Die App ist nicht signiert. Beim ersten Start öffnest du sie deshalb mit Rechtsklick → „Öffnen“, oder du gibst im Terminal `xattr -dr com.apple.quarantine /Applications/Steuerhilfe.app` ein.
- **Windows**: `steuerhilfe-windows-x86_64.zip` entpacken und `steuerhilfe.exe` starten. Falls SmartScreen warnt: „Weitere Informationen“ → „Trotzdem ausführen“.
- **Linux** (x86_64): `steuerhilfe-linux-x86_64.tar.gz` entpacken und `./steuerhilfe` starten. Für die Dateidialoge braucht die App GTK 3.

## Selbst bauen

Du brauchst [Rust](https://rustup.rs) (stable):

```sh
cargo build --release
./target/release/steuerhilfe
```

Unter Linux brauchst du außerdem die Entwicklungspakete für GTK 3, xkbcommon und OpenGL, unter Debian/Ubuntu zum Beispiel `libgtk-3-dev libxkbcommon-dev libgl1-mesa-dev`.

Mit `steuerhilfe --screenshot bild.png` zeichnet die App ein Bild ihres Fensters und beendet sich danach. Deine gespeicherten Daten fasst sie dabei nicht an.

## Änderungen

Siehe [changelog.md](changelog.md).

## Lizenz

[Apache License 2.0](LICENSE). Auch nach dieser Lizenz wird die Software „wie besehen“ und ohne Gewährleistung bereitgestellt.
