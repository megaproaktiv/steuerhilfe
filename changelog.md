# Changelog

Alle wichtigen Änderungen an Steuerhilfe. Das Format folgt [Keep a Changelog](https://keepachangelog.com/de/1.1.0/). Die Versionen folgen [Semantic Versioning](https://semver.org/lang/de/).

## [0.1.0] – 2026-12-07

Erste Version.

### Hinzugefügt

- Blätter, Zeilen und Felder mit Name, Beschreibung und Zeilennummer als Stammdaten, die für alle Jahre gelten und editierbar sind.
- Mitgelieferte Formulare: Hauptvordruck, Anlage Sonderausgaben, Haushaltsnahe Aufwendungen, Sonstiges, Vorsorgeaufwand, AV, S, N, KAP und V.
- Feldarten:
  - Eingabefelder: Text, Datum, Zahl, Ankreuzfeld.
  - Berechnete Felder: Summe, Prozentsatz mit optionalem Höchstbetrag. Ein Zirkelbezug wird erkannt.
- Hauptvordruck:
  - Vier Datumsfelder für den Familienstand (verheiratet, verwitwet, geschieden, dauernd getrennt lebend).
  - Veranlagungsart als Ankreuzfeld.
- Abhängigkeiten je Feld („abhängig von“) und die Anzeige, wo ein Feld verwendet wird.
- Werte, Notizen, „Erledigt“ und „Merken“ je Steuerjahr. Neue Jahre können Texte und Daten aus dem Vorjahr übernehmen.
- „Gemerkt“-Übersicht aller Felder, die man sich zum nochmal Anschauen markiert hat.
- Ausführliche Erklärung zu jedem Feld über das „i“:
  - Aus öffentlichen Quellen zusammengestellt, Stand Steuerjahr 2025.
  - Unter „Stammdaten bearbeiten“ als Markdown editierbar.
  - Der mitgelieferte Text lässt sich wiederherstellen.
- Anlagen (PDF-Belege):
  - Anlegen über Vorlagen, Dateiauswahl oder Ziehen der PDF ins Fenster.
  - Eigene Felder (Text, Betrag in €, Datum), sortierbar und einem Steuerfeld zuordenbar.
  - Zuordnungen lösen und Anlagen löschen.
- Vorlagen für Belege: Lohnsteuerbescheinigung, Jahressteuerbescheinigung, Spendenbescheinigung, Handwerkerrechnung, Nebenkostenabrechnung, Beitragsbescheinigung Krankenversicherung, Darlehen, Grundsteuerbescheid, Mieteinnahmen.
- Markdown-Vorlage je Blatt mit Feldern als Variablen und gerenderter Ausgabe.
- Suche über Feldnamen und Beschreibungen.
- Speichern:
  - Automatisches Speichern.
  - Sichern und Laden als JSON.
  - Automatische, sichere Aktualisierung älterer Dateien mit Sicherungskopie.
- Option `--screenshot <datei.png>` für ein Bild des Fensters.
- Fertige Programme für macOS (Apple Silicon und Intel), Windows und Linux über GitHub Releases.

[0.1.0]: https://github.com/megaproaktiv/steuerhilfe/releases/tag/v0.1.0
