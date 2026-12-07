//! Starting master data: the forms of a German income tax return.
//! Line numbers follow the forms of recent years and are approximate;
//! everything is editable in the app ("Stammdaten bearbeiten").

use crate::model::*;
use std::collections::{BTreeMap, HashMap};

const SEED: &str = r#"
@sheet Hauptvordruck | Einkommensteuererklärung (ESt 1 A) – Mantelbogen
@row 1-6 | Allgemeine Angaben
t HV_Steuernummer | Steuernummer (laut letztem Steuerbescheid)
t HV_Finanzamt | An das Finanzamt (Name des zuständigen Finanzamts)
t HV_Erklaerungsart | Art der Erklärung: Einkommensteuererklärung, Antrag auf Arbeitnehmer-Sparzulage oder Feststellung des verbleibenden Verlustvortrags
@row 7-14 | Steuerpflichtige Person (Person A)
t HV_A_IdNr | Steuerliche Identifikationsnummer (11-stellig, z. B. auf der Lohnsteuerbescheinigung)
t HV_A_Name | Name
t HV_A_Vorname | Vorname
d HV_A_Geburtsdatum | Geburtsdatum
t HV_A_Religion | Religionsschlüssel (z. B. ev, rk; vd = nicht kirchensteuerpflichtig)
t HV_A_Beruf | Ausgeübter Beruf
t HV_A_Strasse | Straße und Hausnummer
t HV_A_PLZ_Ort | Postleitzahl und Wohnort
d HV_A_Verheiratet_seit | Verheiratet / Lebenspartnerschaft begründet seit dem
d HV_A_Verwitwet_seit | Verwitwet seit dem
d HV_A_Geschieden_seit | Geschieden / Lebenspartnerschaft aufgehoben seit dem
d HV_A_Getrennt_seit | Dauernd getrennt lebend seit dem
@row 15-24 | Ehefrau / Ehemann / Person B (nur bei Ehe oder Lebenspartnerschaft)
t HV_B_IdNr | Steuerliche Identifikationsnummer Person B
t HV_B_Name | Name
t HV_B_Vorname | Vorname
d HV_B_Geburtsdatum | Geburtsdatum
t HV_B_Religion | Religionsschlüssel
t HV_B_Beruf | Ausgeübter Beruf
t HV_B_Anschrift | Abweichende Anschrift (nur wenn nicht wie Person A)
@row 25-26 | Veranlagungsart
x HV_Veranlagung | Veranlagungsart (Zutreffendes ankreuzen) | opts: Zusammenveranlagung; Einzelveranlagung; Gütergemeinschaft | dep: HV_A_Verheiratet_seit, HV_A_Verwitwet_seit, HV_A_Geschieden_seit, HV_A_Getrennt_seit
@row 27-30 | Bankverbindung für die Erstattung
t HV_IBAN | IBAN
t HV_BIC | BIC (nur bei ausländischen Konten)
t HV_Kontoinhaber | Kontoinhaber, falls abweichend (Name)
@row 31-34 | Empfangsvollmacht, Mitwirkung und Unterschrift
t HV_Empfangsbevollmaechtigter | Der Steuerbescheid soll einer anderen Person zugesandt werden (Name, Anschrift)
t HV_Mitwirkung | Bei der Anfertigung dieser Steuererklärung hat mitgewirkt (Name, Anschrift, Telefon)
d HV_Datum_Unterschrift | Datum der Unterschrift

@sheet Anlage Sonderausgaben | Sonderausgaben
@row 4-5 | Kirchensteuer
n SA_KiSt_gezahlt | Im Steuerjahr gezahlte Kirchensteuer, soweit nicht über den Lohn oder als Kapitalertragsteuer einbehalten (Vorauszahlungen, Nachzahlungen)
n SA_KiSt_erstattet | Im Steuerjahr erstattete oder angerechnete Kirchensteuer
@row 5-11 | Zuwendungen (Spenden und Mitgliedsbeiträge)
n SA_Spenden_gemeinnuetzig | Zuwendungen zur Förderung steuerbegünstigter Zwecke laut Bestätigungen (gemeinnützig, mildtätig, kirchlich)
n SA_Spenden_Betriebsfinanzamt | Zuwendungen laut Nachweis Betriebsfinanzamt
n SA_Spenden_Ausland | Zuwendungen an Empfänger im EU- / EWR-Ausland
n SA_Spenden_Parteien | Zuwendungen an politische Parteien
n SA_Spenden_Waehlervereinigungen | Zuwendungen an unabhängige Wählervereinigungen
n SA_Spenden_Stiftung | Zuwendungen in das zu erhaltende Vermögen (Vermögensstock) einer Stiftung
s SA_Spenden_Summe | Summe aller Zuwendungen | SA_Spenden_gemeinnuetzig + SA_Spenden_Betriebsfinanzamt + SA_Spenden_Ausland + SA_Spenden_Parteien + SA_Spenden_Waehlervereinigungen + SA_Spenden_Stiftung
@row 12-13 | Berufsausbildung
t SA_Ausbildung_Bezeichnung | Erstmalige Berufsausbildung oder Erststudium: Bezeichnung der Ausbildung
n SA_Ausbildung_Aufwendungen | Aufwendungen für die eigene Berufsausbildung (höchstens 6.000 € je Person) | dep: SA_Ausbildung_Bezeichnung
@row 14-17 | Versorgungsleistungen, Versorgungsausgleich, Unterhalt
n SA_Versorgungsleistungen | Renten und dauernde Lasten (Versorgungsleistungen) aufgrund einer Vermögensübertragung
n SA_Versorgungsausgleich | Ausgleichszahlungen im Rahmen des Versorgungsausgleichs
n SA_Unterhalt_Ehegatte | Unterhaltsleistungen an den geschiedenen oder dauernd getrennt lebenden Ehegatten (Realsplitting, mit Anlage U)

@sheet Anlage Haushaltsnahe Aufwendungen | Steuerermäßigung für haushaltsnahe Aufwendungen (§ 35a EStG)
@row 4 | Geringfügige Beschäftigung im Haushalt (Minijob)
t HHA_Minijob_Art | Art der Tätigkeit (z. B. Haushaltshilfe im Haushaltsscheckverfahren)
n HHA_Minijob | Aufwendungen für geringfügige Beschäftigungen im Privathaushalt
% HHA_Minijob_Erm | Steuerermäßigung: 20 % der Aufwendungen, höchstens 510 € | 20% von HHA_Minijob max 510
@row 5-6 | Sozialversicherungspflichtige Beschäftigung und Dienstleistungen
n HHA_SV_Beschaeftigung | Aufwendungen für sozialversicherungspflichtige Beschäftigungen im Haushalt
n HHA_Dienstleistungen | Haushaltsnahe Dienstleistungen (z. B. Reinigung, Gartenpflege, Winterdienst) – nur Arbeitskosten, unbar bezahlt
n HHA_Pflege | Pflege- und Betreuungsleistungen sowie Kosten der Heimunterbringung (Anteil Dienstleistungen)
s HHA_Dienst_Summe | Summe der begünstigten Aufwendungen für Beschäftigung und Dienstleistungen | HHA_SV_Beschaeftigung + HHA_Dienstleistungen + HHA_Pflege
% HHA_Dienst_Erm | Steuerermäßigung: 20 % der Aufwendungen, höchstens 4.000 € | 20% von HHA_Dienst_Summe max 4000
@row 7 | Handwerkerleistungen
t HHA_Handwerker_Art | Art der Handwerkerleistung (Renovierung, Erhaltung, Modernisierung)
n HHA_Handwerker | Arbeits-, Maschinen- und Fahrtkosten der Handwerker (ohne Material), unbar bezahlt
% HHA_Handwerker_Erm | Steuerermäßigung: 20 % der Arbeitskosten, höchstens 1.200 € | 20% von HHA_Handwerker max 1200
@row 8-10 | Haushalt und Aufteilung
t HHA_Haushalt | Haushalt gemeinsam mit einer anderen alleinstehenden Person geführt (ja / nein, Name)
t HHA_Aufteilung | Aufteilung der Höchstbeträge bei Einzelveranlagung (Anteil Person A / Person B)
@row – | Ergebnis
s HHA_Erm_Summe | Voraussichtliche Steuerermäßigung insgesamt | HHA_Minijob_Erm + HHA_Dienst_Erm + HHA_Handwerker_Erm

@sheet Anlage Sonstiges | Sonstige Angaben und Anträge
@row 4-5 | Verlustabzug
t SO_Verlustruecktrag | Verlustrücktrag in das Vorjahr: soll begrenzt werden oder ganz unterbleiben
n SO_Verlustruecktrag_Betrag | Begrenzung des Verlustrücktrags auf (Betrag)
@row 6-7 | Spenden- und Beitragsvortrag
n SO_Spendenvortrag | Zum 31.12. des Vorjahres festgestellter verbleibender Spendenvortrag
@row 8-9 | Erbschaftsteuer
n SO_ErbSt | Steuerermäßigung bei Belastung mit Erbschaftsteuer: Einkünfte, die der Erbschaftsteuer unterlegen haben
@row 10-11 | Aufteilung bei Einzelveranlagung
t SO_Aufteilung_Ehegatten | Antrag auf hälftige Aufteilung von Sonderausgaben, außergewöhnlichen Belastungen und § 35a-Aufwendungen (ja / nein)
@row 12-14 | Steuerstundungsmodelle und ergänzende Angaben
t SO_Steuerstundung | Einkünfte aus Steuerstundungsmodellen (§ 15b EStG): Bezeichnung
n SO_Steuerstundung_Betrag | Betrag der Einkünfte aus Steuerstundungsmodellen | dep: SO_Steuerstundung
t SO_Ergaenzende_Angaben | Ergänzende Angaben zur Steuererklärung (Freitext, wird vom Finanzamt gesondert geprüft)

@sheet Anlage Vorsorgeaufwand | Vorsorgeaufwendungen
@row 4-10 | Beiträge zur Altersvorsorge
n VA_RV_AN | Arbeitnehmeranteil zur gesetzlichen Rentenversicherung (Lohnsteuerbescheinigung Nr. 23 a)
n VA_RV_berufsstaendisch | Beiträge zu landwirtschaftlichen Alterskassen und berufsständischen Versorgungseinrichtungen (Nr. 23 b)
n VA_RV_AG | Arbeitgeberanteil zur gesetzlichen Rentenversicherung (Nr. 22 a)
n VA_RV_AG_berufsstaendisch | Arbeitgeberanteil zu berufsständischen Versorgungseinrichtungen (Nr. 22 b)
n VA_RV_freiwillig | Beiträge zur gesetzlichen Rentenversicherung, die nicht über den Arbeitgeber gezahlt wurden (z. B. freiwillige Beiträge)
n VA_Ruerup | Beiträge zu zertifizierten Basisrentenverträgen (Rürup) laut Bescheinigung
s VA_Alter_Summe | Summe der Beiträge zur Altersvorsorge | VA_RV_AN + VA_RV_berufsstaendisch + VA_RV_AG + VA_RV_AG_berufsstaendisch + VA_RV_freiwillig + VA_Ruerup
@row 11-21 | Gesetzliche Kranken- und Pflegeversicherung
n VA_KV_AN | Arbeitnehmerbeiträge zur gesetzlichen Krankenversicherung (Nr. 25)
n VA_PV_AN | Arbeitnehmerbeiträge zur sozialen Pflegeversicherung (Nr. 26)
n VA_KV_erstattet | Von der Kranken- und Pflegeversicherung erstattete Beiträge
n VA_KV_ohne_AG | Beiträge zur gesetzlichen Kranken- und Pflegeversicherung, die nicht über den Arbeitgeber gezahlt wurden
n VA_KV_Wahlleistungen | Beiträge zu Wahlleistungen und Zusatzversicherungen (nur begrenzt abziehbar)
@row 22-30 | Private Kranken- und Pflegeversicherung
n VA_PKV_Basis | Beiträge zu privaten Krankenversicherungen (nur Basisabsicherung, laut Bescheinigung)
n VA_PPV | Beiträge zu privaten Pflege-Pflichtversicherungen
n VA_PKV_erstattet | Erstattete Beiträge (Basisabsicherung und Pflege)
n VA_PKV_Zuschuss | Steuerfreie Zuschüsse des Arbeitgebers zur privaten Kranken- und Pflegeversicherung (Nr. 24)
n VA_PKV_Wahl | Beiträge für Wahlleistungen (z. B. Chefarzt, Einbettzimmer)
s VA_KV_Summe | Summe der gezahlten Kranken- und Pflegeversicherungsbeiträge (ohne Abzug von Erstattungen) | VA_KV_AN + VA_PV_AN + VA_KV_ohne_AG + VA_PKV_Basis + VA_PPV
@row 45-50 | Weitere sonstige Vorsorgeaufwendungen
n VA_ALV_AN | Arbeitnehmerbeiträge zur Arbeitslosenversicherung (Nr. 27)
n VA_Erwerbsunfaehigkeit | Beiträge zu Versicherungen gegen Erwerbs- und Berufsunfähigkeit
n VA_Unfall | Beiträge zu Unfallversicherungen
n VA_Haftpflicht | Beiträge zu Haftpflichtversicherungen (z. B. Privat-, Kfz-Haftpflicht)
n VA_Risiko_LV | Beiträge zu Risikolebensversicherungen, die nur für den Todesfall leisten
s VA_Sonstige_Summe | Summe der weiteren sonstigen Vorsorgeaufwendungen | VA_ALV_AN + VA_Erwerbsunfaehigkeit + VA_Unfall + VA_Haftpflicht + VA_Risiko_LV

@sheet Anlage AV | Altersvorsorgebeiträge als Sonderausgaben (Riester, § 10a EStG)
@row 4-6 | Angaben zur Förderberechtigung
t AV_Zulagenummer | Sozialversicherungsnummer oder Zulagenummer
t AV_Beguenstigung | Unmittelbar oder mittelbar begünstigt (z. B. rentenversicherungspflichtig, Beamter, über den Ehegatten)
n AV_Einnahmen_Vorjahr | Beitragspflichtige Einnahmen im Vorjahr (laut Renteninformation oder Lohnsteuerbescheinigung des Vorjahres)
n AV_Besoldung_Vorjahr | Inländische Besoldung oder Amtsbezüge im Vorjahr (Beamte)
s AV_Bemessung | Maßgebliche Einnahmen für den Mindesteigenbeitrag | AV_Einnahmen_Vorjahr + AV_Besoldung_Vorjahr
% AV_Mindesteigenbeitrag | Mindesteigenbeitrag: 4 % der maßgeblichen Einnahmen, höchstens 2.100 € (abzüglich Zulagen) | 4% von AV_Bemessung max 2100
@row 7-10 | Kinderzulage
n AV_Kinder_vor_2008 | Anzahl der Kinder (geboren vor 2008), für die Kinderzulage zusteht
n AV_Kinder_ab_2008 | Anzahl der Kinder (geboren ab 2008), für die Kinderzulage zusteht
@row 31-34 | Altersvorsorgebeiträge laut Anbieterbescheinigung
t AV_Anbieter | Anbieter-, Zertifizierungs- und Vertragsnummer
n AV_Beitraege | Im Steuerjahr gezahlte Altersvorsorgebeiträge (laut Bescheinigung) | dep: AV_Mindesteigenbeitrag, AV_Anbieter

@sheet Anlage S | Einkünfte aus selbständiger Arbeit
@row 4-5 | Gewinn aus freiberuflicher Tätigkeit
t S_Taetigkeit1 | Genaue Berufsbezeichnung oder Tätigkeit (1. Tätigkeit)
n S_Gewinn1 | Gewinn laut Einnahmenüberschussrechnung (Anlage EÜR) für die 1. Tätigkeit | dep: S_Taetigkeit1
t S_Taetigkeit2 | Weitere Tätigkeit (Bezeichnung)
n S_Gewinn2 | Gewinn aus der weiteren Tätigkeit | dep: S_Taetigkeit2
@row 6-8 | Beteiligungen
n S_Beteiligungen | Gewinnanteile aus Beteiligungen an freiberuflichen Gemeinschaften (Gesellschaft, Finanzamt, Steuernummer)
@row 9-11 | Sonstige selbständige Arbeit
t S_Sonstige_Art | Art der sonstigen selbständigen Arbeit (z. B. Aufsichtsrat, Testamentsvollstrecker)
n S_Sonstige | Einkünfte aus sonstiger selbständiger Arbeit | dep: S_Sonstige_Art
@row 12-17 | Veräußerungsgewinne
n S_Veraeusserung | Veräußerungs- oder Aufgabegewinn (§ 18 Abs. 3 EStG)
@row 38-42 | Steuerfreie Einnahmen
n S_Uebungsleiter | Steuerfreie Einnahmen als Übungsleiter, Ausbilder, Erzieher (§ 3 Nr. 26 EStG, bis 3.000 €)
n S_Ehrenamt | Steuerfreie Einnahmen aus ehrenamtlicher Tätigkeit (§ 3 Nr. 26a EStG, bis 840 €)
@row – | Ergebnis
s S_Gewinn_Summe | Summe der Einkünfte aus selbständiger Arbeit | S_Gewinn1 + S_Gewinn2 + S_Beteiligungen + S_Sonstige + S_Veraeusserung

@sheet Anlage N | Einkünfte aus nichtselbständiger Arbeit
@row 4-5 | Allgemeine Angaben
t N_Steuerklasse | Steuerklasse laut Lohnsteuerbescheinigung (1 bis 6)
t N_eTIN | eTIN oder Name des Arbeitgebers (laut Lohnsteuerbescheinigung)
@row 6-10 | Angaben zum Arbeitslohn
n N_Bruttoarbeitslohn | Bruttoarbeitslohn (Lohnsteuerbescheinigung Nr. 3)
n N_Lohnsteuer | Einbehaltene Lohnsteuer (Nr. 4)
n N_Soli | Einbehaltener Solidaritätszuschlag (Nr. 5)
n N_Kirchensteuer | Einbehaltene Kirchensteuer des Arbeitnehmers (Nr. 6)
n N_Kirchensteuer_Ehegatte | Kirchensteuer des Ehegatten bei konfessionsverschiedener Ehe (Nr. 7)
@row 11-27 | Versorgungsbezüge und Entschädigungen
n N_Versorgungsbezuege | Steuerbegünstigte Versorgungsbezüge (Nr. 8)
n N_Entschaedigungen | Entschädigungen und Arbeitslohn für mehrere Jahre, z. B. Abfindung (Nr. 10)
@row 28-30 | Lohnersatzleistungen
n N_Lohnersatz | Kurzarbeitergeld, Zuschuss zum Mutterschaftsgeld, Verdienstausfallentschädigung (Nr. 15)
n N_Elterngeld | Elterngeld, Krankengeld, Arbeitslosengeld und andere Lohnersatzleistungen (laut Bescheinigung der Leistungsträger)
@row 31-39 | Werbungskosten: Wege zwischen Wohnung und erster Tätigkeitsstätte
t N_Taetigkeitsstaette | Erste Tätigkeitsstätte (PLZ, Ort, Straße)
n N_Arbeitstage | Anzahl der Arbeitstage, an denen die Tätigkeitsstätte aufgesucht wurde
n N_Entfernung | Einfache Entfernung in km (kürzeste Straßenverbindung)
n N_Pendlerpauschale | Entfernungspauschale (Tage × km × 0,30 €, ab dem 21. km 0,38 €) | dep: N_Arbeitstage, N_Entfernung, N_Taetigkeitsstaette
n N_AG_Fahrtkostenzuschuss | Steuerfreie oder pauschal besteuerte Arbeitgeberleistungen für Fahrten (Nr. 17 und 18) – wird abgezogen
@row 41-48 | Werbungskosten: Arbeitsmittel, Homeoffice und weitere
n N_Berufsverbaende | Beiträge zu Berufsverbänden (z. B. Gewerkschaft)
n N_Arbeitsmittel | Aufwendungen für Arbeitsmittel (z. B. Computer, Fachliteratur, Berufskleidung)
n N_Homeoffice_Tage | Anzahl der Tage mit Tätigkeit überwiegend in der häuslichen Wohnung
n N_Homeoffice | Tagespauschale für Homeoffice (6 € je Tag, höchstens 1.260 €) | dep: N_Homeoffice_Tage
n N_Fortbildung | Fortbildungskosten (Kurse, Fachbücher, Fahrtkosten zur Fortbildung)
n N_Weitere_WK | Weitere Werbungskosten (z. B. Kontoführung 16 €, Bewerbungskosten, Umzugskosten)
@row 49-60 | Reisekosten bei beruflich veranlassten Auswärtstätigkeiten
n N_Reisekosten_Fahrt | Fahrt- und Übernachtungskosten, Reisenebenkosten
n N_Verpflegung | Verpflegungsmehraufwendungen (Pauschalen)
n N_Reisekosten_Erstattung | Vom Arbeitgeber steuerfrei ersetzt (wird abgezogen)
@row 61-87 | Doppelte Haushaltsführung
n N_Doppelte_HH | Mehraufwendungen für doppelte Haushaltsführung (Unterkunft, Familienheimfahrten, Verpflegung)
@row – | Ergebnis
s N_Werbungskosten_Summe | Summe der Werbungskosten (vor Abzug der Arbeitgebererstattungen) | N_Pendlerpauschale + N_Berufsverbaende + N_Arbeitsmittel + N_Homeoffice + N_Fortbildung + N_Weitere_WK + N_Reisekosten_Fahrt + N_Verpflegung + N_Doppelte_HH
s N_Steuerabzug_Summe | Summe der einbehaltenen Steuern (Lohnsteuer, Solidaritätszuschlag, Kirchensteuer) | N_Lohnsteuer + N_Soli + N_Kirchensteuer

@sheet Anlage KAP | Einkünfte aus Kapitalvermögen
@row 4-6 | Anträge
t KAP_Guenstigerpruefung | Antrag auf Günstigerprüfung (persönlicher Steuersatz, falls günstiger) – ja / nein
t KAP_Ueberpruefung | Antrag auf Überprüfung des Steuereinbehalts für bestimmte Kapitalerträge – ja / nein
@row 7-15 | Kapitalerträge, die dem inländischen Steuerabzug unterlegen haben
n KAP_Ertraege_inl | Kapitalerträge laut Steuerbescheinigung(en)
n KAP_Aktiengewinne | Darin enthaltene Gewinne aus Aktienveräußerungen | dep: KAP_Ertraege_inl
n KAP_Verluste_ohne_Aktien | Nicht ausgeglichene Verluste ohne Verluste aus Aktienveräußerungen (Verlustbescheinigung)
n KAP_Verluste_Aktien | Nicht ausgeglichene Verluste aus der Veräußerung von Aktien (Verlustbescheinigung)
@row 16-17 | Sparer-Pauschbetrag
n KAP_SPB_inl | In Anspruch genommener Sparer-Pauschbetrag für Erträge mit Steuerabzug (höchstens 1.000 €, zusammen veranlagt 2.000 €)
n KAP_SPB_ausl | In Anspruch genommener Sparer-Pauschbetrag für Erträge ohne Steuerabzug
@row 18-26 | Kapitalerträge, die nicht dem inländischen Steuerabzug unterlegen haben
n KAP_Ertraege_ohne_inl | Inländische Kapitalerträge ohne Steuerabzug (z. B. Privatdarlehen, Erstattungszinsen)
n KAP_Ertraege_ausl | Ausländische Kapitalerträge (z. B. Auslandsdepot)
s KAP_Ertraege_ohne_Abzug_Summe | Summe der Erträge ohne Steuerabzug | KAP_Ertraege_ohne_inl + KAP_Ertraege_ausl
@row 37-42 | Steuerabzugsbeträge
n KAP_KapESt | Kapitalertragsteuer laut Steuerbescheinigung(en)
n KAP_Soli | Solidaritätszuschlag
n KAP_KiSt | Kirchensteuer zur Kapitalertragsteuer
n KAP_Quellensteuer | Anrechenbare, noch nicht angerechnete ausländische Steuern
@row – | Ergebnis
s KAP_Ertraege_Summe | Summe aller Kapitalerträge | KAP_Ertraege_inl + KAP_Ertraege_ohne_Abzug_Summe
s KAP_Steuer_Summe | Summe der einbehaltenen Steuern | KAP_KapESt + KAP_Soli + KAP_KiSt
% KAP_Abgeltung_Schaetzung | Grobe Schätzung: 25 % Abgeltungsteuer auf Erträge ohne Steuerabzug | 25% von KAP_Ertraege_ohne_Abzug_Summe

@sheet Anlage V | Einkünfte aus Vermietung und Verpachtung (je Objekt eine Anlage V)
@row 4-8 | Angaben zum Objekt
t V_Lage | Lage des Grundstücks / der Wohnung (Straße, Hausnummer, PLZ, Ort)
t V_Aktenzeichen | Einheitswert- bzw. Grundsteuer-Aktenzeichen
d V_Angeschafft | Angeschafft am
d V_Fertiggestellt | Fertiggestellt am
d V_Veraeussert | Veräußert / übertragen am
t V_Wohnungen | Anzahl der Wohnungen
n V_Wohnflaeche | Gesamtwohnfläche in m²
n V_Wohnflaeche_eigen | Davon eigengenutzte oder unentgeltlich überlassene Wohnfläche in m²
x V_Nutzung | Art der Nutzung (Zutreffendes ankreuzen) | opts: Ferienwohnung; Vermietung an Angehörige; Verbilligte Vermietung (unter 50 % der ortsüblichen Miete) | dep: V_Wohnflaeche_eigen
@row 9-20 | Einnahmen
n V_Miete_Wohnungen | Mieteinnahmen für Wohnungen (ohne Umlagen)
n V_Miete_andere | Mieteinnahmen für andere Räume (z. B. Gewerbe, Garagen, Stellplätze)
n V_Umlagen | Vereinnahmte Umlagen (Nebenkosten-Vorauszahlungen) einschließlich Nachzahlungen
n V_Umlagen_Erstattung | Erstattete Umlagen aus Nebenkostenabrechnungen (als negative Zahl eintragen, z. B. -150)
n V_Miete_Vorjahre | Vereinnahmte Mieten für frühere Jahre oder Vorauszahlungen für spätere Jahre
n V_Einnahmen_sonstige | Sonstige Einnahmen (z. B. verrechnete Mietkaution, Werbeflächen, Zuschüsse)
s V_Einnahmen_Summe | Summe der Einnahmen | V_Miete_Wohnungen + V_Miete_andere + V_Umlagen + V_Umlagen_Erstattung + V_Miete_Vorjahre + V_Einnahmen_sonstige
@row 33-35 | Werbungskosten: Absetzung für Abnutzung (AfA)
n V_Gebaeude_AK | Anschaffungs- oder Herstellungskosten des Gebäudes (ohne Grund und Boden)
% V_AfA | Lineare Gebäude-AfA (2 % üblich, 2,5 % vor 1925 gebaut, 3 % ab 2023 fertiggestellt – Satz unter „Stammdaten bearbeiten“ anpassen) | 2% von V_Gebaeude_AK | dep: V_Angeschafft, V_Fertiggestellt
n V_AfA_beweglich | AfA für bewegliche Wirtschaftsgüter (z. B. Einbauküche)
@row 36-38 | Werbungskosten: Finanzierung
n V_Schuldzinsen | Schuldzinsen (laut Jahreskontoauszug des Darlehens)
n V_Geldbeschaffung | Geldbeschaffungskosten (z. B. Disagio, Notar- und Grundbuchkosten der Finanzierung)
@row 39-45 | Werbungskosten: Erhaltung und Betrieb
n V_Erhaltung | Sofort abziehbare Erhaltungsaufwendungen (Reparaturen, Renovierung)
n V_Erhaltung_verteilt | Anteil verteilter Erhaltungsaufwendungen aus früheren Jahren
n V_Grundsteuer | Grundsteuer
n V_Muell_Strasse | Straßenreinigung, Müllabfuhr
n V_Wasser | Wasserversorgung, Entwässerung, Hausbeleuchtung
n V_Heizung | Heizung, Warmwasser
n V_Schornsteinfeger | Schornsteinfeger, Hausreinigung, Ungezieferbekämpfung
n V_Versicherungen | Versicherungen (Gebäude-, Haftpflichtversicherung)
@row 46-50 | Werbungskosten: Verwaltung und Sonstiges
n V_Hausgeld | Hausgeld / Verwaltungskosten (ohne Erhaltungsrücklage)
n V_Fahrtkosten | Fahrtkosten zum Objekt
n V_Sonstige_WK | Sonstige Werbungskosten (z. B. Kontoführung, Steuerberatung, Inserate, Rechtskosten)
@row – | Ergebnis
s V_Werbungskosten_Summe | Summe der Werbungskosten | V_AfA + V_AfA_beweglich + V_Schuldzinsen + V_Geldbeschaffung + V_Erhaltung + V_Erhaltung_verteilt + V_Grundsteuer + V_Muell_Strasse + V_Wasser + V_Heizung + V_Schornsteinfeger + V_Versicherungen + V_Hausgeld + V_Fahrtkosten + V_Sonstige_WK
% V_Werbungskosten_Abzug | Werbungskosten als Abzug (Hilfsfeld: die Summe mit minus) | -100% von V_Werbungskosten_Summe
s V_Ueberschuss | Überschuss (+) oder Verlust (−) aus diesem Objekt: Einnahmen minus Werbungskosten | V_Einnahmen_Summe + V_Werbungskosten_Abzug

@preset Lohnsteuerbescheinigung
t Arbeitgeber
n Bruttoarbeitslohn (Nr. 3) -> N_Bruttoarbeitslohn
n Lohnsteuer (Nr. 4) -> N_Lohnsteuer
n Solidaritätszuschlag (Nr. 5) -> N_Soli
n Kirchensteuer (Nr. 6) -> N_Kirchensteuer
n AG-Anteil Rentenversicherung (Nr. 22 a) -> VA_RV_AG
n AN-Anteil Rentenversicherung (Nr. 23 a) -> VA_RV_AN
n AN-Beiträge Krankenversicherung (Nr. 25) -> VA_KV_AN
n AN-Beiträge Pflegeversicherung (Nr. 26) -> VA_PV_AN
n AN-Beiträge Arbeitslosenversicherung (Nr. 27) -> VA_ALV_AN
@preset Jahressteuerbescheinigung (Bank)
t Bank / Depot
n Kapitalerträge -> KAP_Ertraege_inl
n davon Gewinne aus Aktienveräußerungen -> KAP_Aktiengewinne
n In Anspruch genommener Sparer-Pauschbetrag -> KAP_SPB_inl
n Kapitalertragsteuer -> KAP_KapESt
n Solidaritätszuschlag -> KAP_Soli
n Kirchensteuer -> KAP_KiSt
@preset Spendenbescheinigung
t Empfänger
d Datum der Zuwendung
n Betrag -> SA_Spenden_gemeinnuetzig
@preset Handwerkerrechnung
t Firma
d Rechnungsdatum
n Arbeitskosten (Lohn, Maschinen, Fahrt) -> HHA_Handwerker
n Materialkosten (nicht begünstigt)
@preset Nebenkostenabrechnung
t Vermieter / Hausverwaltung
n Haushaltsnahe Dienstleistungen -> HHA_Dienstleistungen
n Handwerkerleistungen -> HHA_Handwerker
@preset Beitragsbescheinigung Krankenversicherung
t Versicherung
n Beiträge Basisabsicherung -> VA_PKV_Basis
n Beiträge Pflege-Pflichtversicherung -> VA_PPV
n Beiträge Wahlleistungen -> VA_PKV_Wahl
n Erstattungen -> VA_PKV_erstattet
@preset Darlehen Jahreskontoauszug
t Bank / Darlehensnummer
n Gezahlte Zinsen -> V_Schuldzinsen
n Tilgung (nicht abziehbar)
@preset Grundsteuerbescheid
t Gemeinde / Aktenzeichen
n Grundsteuer für das Jahr -> V_Grundsteuer
@preset Mieteinnahmen (Kontoauszüge)
t Mieter / Wohnung
n Kaltmiete im Jahr -> V_Miete_Wohnungen
n Nebenkostenvorauszahlungen -> V_Umlagen
"#;

/// One-time updates, applied once to saved files (see `migrate`).
pub const UPDATES: &[&str] = &["anlage_v", "anlage_datum", "hilfe"];

enum PendingCalc {
    Sum(Vec<String>),
    Percent(f64, String, Option<f64>),
}

pub fn build() -> Data {
    let mut data = Data {
        next_id: 0,
        sheets: Vec::new(),
        years: BTreeMap::new(),
        presets: Vec::new(),
        ui_year: Some(2025),
        applied_updates: UPDATES.iter().map(|s| s.to_string()).collect(),
    };
    let mut names: HashMap<String, Fid> = HashMap::new();
    let mut pending: Vec<(Fid, Option<PendingCalc>, Vec<String>)> = Vec::new();
    let mut presets_raw: Vec<(String, Vec<(AttKind, String, Option<String>)>)> = Vec::new();
    let mut in_preset = false;

    for raw in SEED.lines() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        if let Some(rest) = line.strip_prefix("@sheet ") {
            in_preset = false;
            let (short, title) = rest.split_once('|').unwrap_or((rest, ""));
            let id = data.new_id();
            data.sheets.push(Sheet {
                id,
                short: short.trim().to_string(),
                title: title.trim().to_string(),
                template: String::new(),
                rows: Vec::new(),
            });
            continue;
        }
        if let Some(rest) = line.strip_prefix("@row ") {
            let (no, title) = rest.split_once('|').unwrap_or((rest, ""));
            let id = data.new_id();
            data.sheets.last_mut().unwrap().rows.push(Row {
                id,
                line: no.trim().to_string(),
                title: title.trim().to_string(),
                fields: Vec::new(),
            });
            continue;
        }
        if let Some(rest) = line.strip_prefix("@preset ") {
            in_preset = true;
            presets_raw.push((rest.trim().to_string(), Vec::new()));
            continue;
        }
        let (code, rest) = line.split_at(1);
        let rest = rest.trim();
        if in_preset {
            let kind = match code { "n" => AttKind::Number, "d" => AttKind::Date, _ => AttKind::Text };
            let (name, target) = match rest.split_once("->") {
                Some((a, b)) => (a.trim().to_string(), Some(b.trim().to_string())),
                None => (rest.to_string(), None),
            };
            presets_raw.last_mut().unwrap().1.push((kind, name, target));
            continue;
        }
        let parts: Vec<&str> = rest.split('|').map(|p| p.trim()).collect();
        let name = parts[0].to_string();
        let desc = parts.get(1).copied().unwrap_or("").to_string();
        let mut calc = None;
        let mut deps = Vec::new();
        let mut options = Vec::new();
        for p in parts.iter().skip(2) {
            if let Some(d) = p.strip_prefix("dep:") {
                deps = d.split(',').map(|s| s.trim().to_string()).collect();
            } else if let Some(o) = p.strip_prefix("opts:") {
                options = checked_list(o);
            } else if code == "s" {
                calc = Some(PendingCalc::Sum(p.split('+').map(|s| s.trim().to_string()).collect()));
            } else if code == "%" {
                // "20% von X max 510"
                let (pct, rest) = p.split_once("% von ").unwrap();
                let (base, max) = match rest.split_once(" max ") {
                    Some((b, m)) => (b.trim().to_string(), m.trim().parse().ok()),
                    None => (rest.trim().to_string(), None),
                };
                calc = Some(PendingCalc::Percent(pct.trim().parse().unwrap_or(0.0), base, max));
            }
        }
        let kind = match code {
            "t" => FieldKind::Input(InputType::Text),
            "d" => FieldKind::Input(InputType::Date),
            "n" => FieldKind::Input(InputType::Number),
            "x" => FieldKind::Input(InputType::Check),
            "s" => FieldKind::Calc(Calc::Sum(Vec::new())),
            _ => FieldKind::Calc(Calc::Percent { of: None, percent: 0.0, max: None }),
        };
        let id = data.new_id();
        names.insert(name.clone(), id);
        pending.push((id, calc, deps));
        let row = data.sheets.last_mut().unwrap().rows.last_mut().unwrap();
        row.fields.push(Field {
            id,
            name,
            description: desc,
            kind,
            depends_on: Vec::new(),
            options,
            help: String::new(),
        });
    }
    let help = help_texts();
    for s in &mut data.sheets {
        for r in &mut s.rows {
            for f in &mut r.fields {
                if let Some(h) = help.get(&f.name) {
                    f.help = h.clone();
                }
            }
        }
    }

    let idx = data.index();
    for (id, calc, deps) in pending {
        let f = data.field_mut(&idx, id).unwrap();
        f.depends_on = deps.iter().filter_map(|d| names.get(d).copied()).collect();
        match calc {
            Some(PendingCalc::Sum(list)) => {
                f.kind = FieldKind::Calc(Calc::Sum(list.iter().filter_map(|n| names.get(n).copied()).collect()))
            }
            Some(PendingCalc::Percent(p, base, max)) => {
                f.kind = FieldKind::Calc(Calc::Percent {
                    of: names.get(&base).copied(),
                    percent: p,
                    max,
                })
            }
            None => {}
        }
    }
    for s in &mut data.sheets {
        s.template = default_template(s);
    }
    data.presets = presets_raw
        .into_iter()
        .map(|(name, fields)| Preset {
            name,
            fields: fields
                .into_iter()
                .map(|(kind, name, target)| PresetField {
                    name,
                    kind,
                    target: target.and_then(|t| names.get(&t).copied()),
                })
                .collect(),
        })
        .collect();
    data.years.insert(2025, YearData::default());
    data
}

/// Bring a saved tax file up to the current form layout. Safe to run on every load.
/// Returns true when something changed.
pub fn migrate(data: &mut Data) -> bool {
    let mut changed = false;
    let fresh = build();
    let fresh_idx = fresh.index();
    let fresh_by_name = |name: &str| -> Option<Field> {
        fresh_idx
            .keys()
            .filter_map(|id| fresh.field(&fresh_idx, *id))
            .find(|f| f.name == name)
            .cloned()
    };

    // 1. Familienstand: one date field becomes four.
    let idx = data.index();
    let old = data.all_field_ids().into_iter().find(|id| {
        data.field(&idx, *id).map(|f| f.name == "HV_A_Familienstand_seit").unwrap_or(false)
    });
    if let Some(old_id) = old {
        let (si, ri, fi) = idx[&old_id];
        let template_was_default = data.sheets[si].template == default_template(&data.sheets[si]);
        let mut new_ids = Vec::new();
        for (k, name) in ["HV_A_Verheiratet_seit", "HV_A_Verwitwet_seit", "HV_A_Geschieden_seit", "HV_A_Getrennt_seit"]
            .iter()
            .enumerate()
        {
            let Some(mut f) = fresh_by_name(name) else { continue };
            f.id = data.new_id();
            f.depends_on.clear();
            new_ids.push(f.id);
            data.sheets[si].rows[ri].fields.insert(fi + 1 + k, f);
        }
        // the old date and note move to the first new field (the person can move it)
        if let Some(first) = new_ids.first().copied() {
            for yd in data.years.values_mut() {
                if let Some(v) = yd.values.remove(&old_id) {
                    yd.values.insert(first, v);
                }
                if let Some(n) = yd.notes.remove(&old_id) {
                    yd.notes.insert(first, n);
                }
            }
            for s in &mut data.sheets {
                for r in &mut s.rows {
                    for f in &mut r.fields {
                        if let Some(pos) = f.depends_on.iter().position(|d| *d == old_id) {
                            f.depends_on.remove(pos);
                            for (k, id) in new_ids.iter().enumerate() {
                                f.depends_on.insert(pos + k, *id);
                            }
                        }
                    }
                }
            }
        }
        data.remove_field(old_id);
        if template_was_default {
            data.sheets[si].template = default_template(&data.sheets[si]);
        }
        changed = true;
    }

    // 2. Veranlagungsart becomes an Ankreuzfeld; Gütergemeinschaft is one of its boxes.
    let idx = data.index();
    let find = |data: &Data, name: &str| {
        data.all_field_ids().into_iter().find(|id| data.field(&idx, *id).map(|f| f.name == name).unwrap_or(false))
    };
    if let Some(v_id) = find(data, "HV_Veranlagung") {
        let is_text = matches!(data.field(&idx, v_id).map(|f| &f.kind), Some(FieldKind::Input(InputType::Text)));
        if is_text {
            let (si, _, _) = idx[&v_id];
            let template_was_default = data.sheets[si].template == default_template(&data.sheets[si]);
            let guet_id = find(data, "HV_Guetergemeinschaft");
            for yd in data.years.values_mut() {
                let old = yd.values.get(&v_id).cloned().unwrap_or_default().to_lowercase();
                let mut ticks = Vec::new();
                if old.contains("zusammen") {
                    ticks.push("Zusammenveranlagung");
                } else if old.contains("einzel") {
                    ticks.push("Einzelveranlagung");
                }
                let guet = guet_id.and_then(|g| yd.values.get(&g)).map(|s| s.trim().to_lowercase()).unwrap_or_default();
                if guet.starts_with('j') || guet == "x" {
                    ticks.push("Gütergemeinschaft");
                }
                let previous = yd.values.remove(&v_id).unwrap_or_default();
                if !ticks.is_empty() {
                    yd.values.insert(v_id, ticks.join("; "));
                }
                // keep anything that couldn't be turned into a tick as a note
                if !previous.trim().is_empty() && ticks.is_empty() {
                    let note = yd.notes.entry(v_id).or_default();
                    if !note.is_empty() {
                        note.push('\n');
                    }
                    note.push_str(&format!("Früherer Eintrag: {}", previous.trim()));
                }
            }
            if let Some(fresh_f) = fresh_by_name("HV_Veranlagung") {
                let f = data.field_mut(&idx, v_id).unwrap();
                f.kind = fresh_f.kind;
                f.options = fresh_f.options;
                f.description = fresh_f.description;
            }
            if let Some(g) = guet_id {
                data.remove_field(g);
            }
            if template_was_default {
                data.sheets[si].template = default_template(&data.sheets[si]);
            }
            changed = true;
        }
    }

    // 3. Anlage V (rental income) and its attachment presets; applied once, so a
    //    sheet the person deletes later stays deleted.
    if !data.applied_updates.iter().any(|u| u == "anlage_v") {
        if !data.sheets.iter().any(|s| s.short == "Anlage V") {
            if let Some(fs) = fresh.sheets.iter().find(|s| s.short == "Anlage V") {
                add_sheet_from(data, &fresh, fs);
            }
        }
        for name in ["Darlehen Jahreskontoauszug", "Grundsteuerbescheid", "Mieteinnahmen (Kontoauszüge)"] {
            if data.presets.iter().any(|p| p.name == name) {
                continue;
            }
            if let Some(p) = fresh.presets.iter().find(|p| p.name == name) {
                let mut p = p.clone();
                for pf in &mut p.fields {
                    pf.target = pf.target.and_then(|t| remap_by_name(data, &fresh, t));
                }
                data.presets.push(p);
            }
        }
        data.applied_updates.push("anlage_v".into());
        changed = true;
    }

    // 4. Date fields in attachments: the seeded date entries of presets become dates.
    if !data.applied_updates.iter().any(|u| u == "anlage_datum") {
        for p in &mut data.presets {
            for pf in &mut p.fields {
                if pf.kind == AttKind::Text && (pf.name == "Datum der Zuwendung" || pf.name == "Rechnungsdatum") {
                    pf.kind = AttKind::Date;
                }
            }
        }
        for yd in data.years.values_mut() {
            for a in &mut yd.attachments {
                for af in &mut a.fields {
                    let is_date_name = af.name == "Datum der Zuwendung" || af.name == "Rechnungsdatum";
                    if af.kind == AttKind::Text && is_date_name && (af.value.trim().is_empty() || valid_date(&af.value)) {
                        af.kind = AttKind::Date;
                    }
                }
            }
        }
        data.applied_updates.push("anlage_datum".into());
        changed = true;
    }

    // 5. Detailed help texts: fill fields that have none yet (own texts stay untouched).
    if !data.applied_updates.iter().any(|u| u == "hilfe") {
        let help = help_texts();
        for s in &mut data.sheets {
            for r in &mut s.rows {
                for f in &mut r.fields {
                    if f.help.trim().is_empty() {
                        if let Some(h) = help.get(&f.name) {
                            f.help = h.clone();
                        }
                    }
                }
            }
        }
        data.applied_updates.push("hilfe".into());
        changed = true;
    }
    changed
}

/// The researched help texts (help/*.md), by field name.
/// Format: a line `## FIELD_NAME` starts an entry; everything up to the next such line is its Markdown.
pub fn help_texts() -> &'static HashMap<String, String> {
    static TEXTS: std::sync::OnceLock<HashMap<String, String>> = std::sync::OnceLock::new();
    TEXTS.get_or_init(parse_help)
}

fn parse_help() -> HashMap<String, String> {
    const FILES: &[&str] = &[
        include_str!("../help/hauptvordruck.md"),
        include_str!("../help/sa_sonstiges_s.md"),
        include_str!("../help/hha_kap.md"),
        include_str!("../help/vorsorge_av.md"),
        include_str!("../help/anlage_n.md"),
        include_str!("../help/anlage_v.md"),
    ];
    let mut out = HashMap::new();
    for text in FILES {
        let mut name: Option<String> = None;
        let mut body = String::new();
        let mut flush = |name: &mut Option<String>, body: &mut String| {
            if let Some(n) = name.take() {
                out.insert(n, body.trim().to_string());
            }
            body.clear();
        };
        for line in text.lines() {
            let key = line.strip_prefix("## ").map(str::trim).filter(|k| {
                !k.is_empty() && k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
            });
            if let Some(k) = key {
                flush(&mut name, &mut body);
                name = Some(k.to_string());
            } else if name.is_some() {
                body.push_str(line);
                body.push('\n');
            }
        }
        flush(&mut name, &mut body);
    }
    out
}

/// The field in `data` with the same name as field `fid` of `fresh`.
fn remap_by_name(data: &Data, fresh: &Data, fid: Fid) -> Option<Fid> {
    let fidx = fresh.index();
    let name = &fresh.field(&fidx, fid)?.name;
    let idx = data.index();
    data.all_field_ids().into_iter().find(|id| data.field(&idx, *id).map(|f| &f.name == name).unwrap_or(false))
}

/// Copy a sheet of the starting forms into `data` with new ids.
fn add_sheet_from(data: &mut Data, fresh: &Data, fs: &Sheet) {
    let mut map: HashMap<Fid, Fid> = HashMap::new();
    for r in &fs.rows {
        for f in &r.fields {
            let id = data.new_id();
            map.insert(f.id, id);
        }
    }
    let re = |data: &Data, id: Fid| map.get(&id).copied().or_else(|| remap_by_name(data, fresh, id));
    let mut sheet = fs.clone();
    sheet.id = data.new_id();
    for r in &mut sheet.rows {
        r.id = data.new_id();
        for f in &mut r.fields {
            f.id = map[&f.id];
            f.depends_on = f.depends_on.iter().filter_map(|d| re(data, *d)).collect();
            match &mut f.kind {
                FieldKind::Calc(Calc::Sum(ids)) => *ids = ids.iter().filter_map(|d| re(data, *d)).collect(),
                FieldKind::Calc(Calc::Percent { of, .. }) => *of = of.and_then(|o| re(data, o)),
                _ => {}
            }
        }
    }
    data.sheets.push(sheet);
}

#[cfg(test)]
mod tests {
    #[test]
    fn adds_anlage_v_once() {
        use crate::model::*;
        let mut d = super::build();
        let pos = d.sheets.iter().position(|s| s.short == "Anlage V").unwrap();
        d.sheets.remove(pos);
        d.presets.retain(|p| p.name != "Grundsteuerbescheid");
        d.applied_updates.clear();
        assert!(super::migrate(&mut d));
        let s = d.sheets.iter().find(|s| s.short == "Anlage V").expect("added");
        let idx = d.index();
        let by = |n: &str| d.all_field_ids().into_iter().find(|i| d.field(&idx, *i).unwrap().name == n).unwrap();
        // calculations point at the new fields
        let ids = [by("V_Miete_Wohnungen"), by("V_Grundsteuer"), by("V_Gebaeude_AK"), by("V_Ueberschuss")];
        let target = by("V_Grundsteuer");
        let yd = d.years.get_mut(&2025).unwrap();
        yd.values.insert(ids[0], "12.000".into());
        yd.values.insert(ids[1], "400".into());
        yd.values.insert(ids[2], "200.000".into());
        let yd = &d.years[&2025];
        let mut ev = Evaluator::new(&d, yd, &idx);
        assert_eq!(ev.eval(ids[3]), Val::Num(12000.0 - 400.0 - 4000.0));
        assert!(s.rows.iter().all(|r| r.fields.iter().all(|f| idx.contains_key(&f.id))));
        let p = d.presets.iter().find(|p| p.name == "Grundsteuerbescheid").unwrap();
        assert_eq!(p.fields[1].target, Some(target));
        // deleted again by the person: not re-added
        let pos = d.sheets.iter().position(|s| s.short == "Anlage V").unwrap();
        d.sheets.remove(pos);
        assert!(!super::migrate(&mut d));
        assert!(!d.sheets.iter().any(|s| s.short == "Anlage V"));
    }

    use crate::model::*;

    /// A file saved by the first version: one Familienstand date, Veranlagung as text.
    #[test]
    fn migrates_old_layout() {
        let mut d = super::build();
        let idx = d.index();
        let id_of = |d: &Data, idx: &Index, n: &str| d.all_field_ids().into_iter().find(|i| d.field(idx, *i).unwrap().name == n).unwrap();
        let verh = id_of(&d, &idx, "HV_A_Verheiratet_seit");
        let (si, ri, fi) = idx[&verh];
        // rebuild the old layout
        for n in ["HV_A_Verwitwet_seit", "HV_A_Geschieden_seit", "HV_A_Getrennt_seit"] {
            let i = id_of(&d, &d.index(), n);
            d.remove_field(i);
        }
        {
            let f = &mut d.sheets[si].rows[ri].fields[fi];
            f.name = "HV_A_Familienstand_seit".into();
        }
        let v = id_of(&d, &d.index(), "HV_Veranlagung");
        let idx = d.index();
        let f = d.field_mut(&idx, v).unwrap();
        f.kind = FieldKind::Input(InputType::Text);
        f.options.clear();
        f.depends_on = vec![verh];
        let (vsi, vri, _) = idx[&v];
        let gid = d.new_id();
        d.sheets[vsi].rows[vri].fields.push(Field { id: gid, name: "HV_Guetergemeinschaft".into(), description: String::new(), kind: FieldKind::Input(InputType::Text), depends_on: vec![], options: vec![], help: String::new() });
        let yd = d.years.get_mut(&2025).unwrap();
        yd.values.insert(verh, "12.05.2018".into());
        yd.values.insert(v, "Zusammenveranlagung".into());
        yd.values.insert(gid, "ja".into());

        assert!(super::migrate(&mut d));
        assert!(!super::migrate(&mut d), "second run changes nothing");
        let idx = d.index();
        let names: Vec<String> = d.sheets[si].rows[ri].fields.iter().map(|f| f.name.clone()).collect();
        for n in ["HV_A_Verheiratet_seit", "HV_A_Verwitwet_seit", "HV_A_Geschieden_seit", "HV_A_Getrennt_seit"] {
            assert!(names.contains(&n.to_string()), "{n}");
        }
        assert!(!names.contains(&"HV_A_Familienstand_seit".to_string()));
        let verh2 = id_of(&d, &idx, "HV_A_Verheiratet_seit");
        assert_eq!(d.years[&2025].values[&verh2], "12.05.2018");
        let vf = d.field(&idx, v).unwrap();
        assert_eq!(vf.kind, FieldKind::Input(InputType::Check));
        assert_eq!(vf.depends_on.len(), 4);
        assert_eq!(d.years[&2025].values[&v], "Zusammenveranlagung; Gütergemeinschaft");
        assert!(d.all_field_ids().into_iter().all(|i| d.field(&idx, i).unwrap().name != "HV_Guetergemeinschaft"));
        assert!(!d.sheets[si].template.contains("Familienstand_seit"));
    }

    #[test]
    fn every_field_has_help() {
        let d = super::build();
        let mut names = std::collections::HashSet::new();
        let mut missing = Vec::new();
        for s in &d.sheets {
            for r in &s.rows {
                for f in &r.fields {
                    names.insert(f.name.clone());
                    if f.help.trim().len() < 80 {
                        missing.push(f.name.clone());
                    }
                }
            }
        }
        assert!(missing.is_empty(), "ohne Erklärung: {missing:?}");
        let unknown: Vec<_> = super::help_texts().keys().filter(|k| !names.contains(*k)).collect();
        assert!(unknown.is_empty(), "Erklärung zu unbekanntem Feld: {unknown:?}");
    }

    #[test]
    fn seed_resolves_everything() {
        let d = super::build();
        assert_eq!(d.sheets.len(), 10);
        let idx = d.index();
        for s in &d.sheets {
            for r in &s.rows {
                for f in &r.fields {
                    if let crate::model::FieldKind::Calc(crate::model::Calc::Percent { of, .. }) = &f.kind {
                        assert!(of.is_some(), "{}", f.name);
                    }
                    if let crate::model::FieldKind::Calc(crate::model::Calc::Sum(ids)) = &f.kind {
                        assert!(!ids.is_empty(), "{}", f.name);
                        for i in ids {
                            assert!(idx.contains_key(i));
                        }
                    }
                }
            }
        }
        for p in &d.presets {
            for f in &p.fields {
                if f.kind == crate::model::AttKind::Number && !f.name.starts_with("Material") && !f.name.starts_with("Tilgung") {
                    assert!(f.target.is_some(), "{} {}", p.name, f.name);
                }
            }
        }
    }
}
