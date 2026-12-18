# Termin aus Text oder Foto

Stand: 2026-12-18 · Status: Entwurf, noch nicht freigegeben, nichts davon gebaut · Zum Ausprobieren:
`.scratch/termin-aus-text/index.html` · Grundlage: [benutzerfuehrung.md](benutzerfuehrung.md) §5

**In einem Satz:** Man teilt eine Nachricht oder ein Foto mit Daylet, *Neuer Termin* geht ausgefüllt auf, man prüft und sichert.

## 1. Grundsätze

- **Die KI füllt ein Blatt, mehr nicht.** Sie sichert nie, ändert keine vorhandenen Termine und hat keinen eigenen Bereich.
- **Ohne KI bleibt alles, wie es ist.** Solange kein Zugang eingerichtet ist, sieht man nichts davon.
- **Verschickt wird nur, was man teilt,** dazu das heutige Datum. Nie Kalender, Adressbuch oder andere Termine.
- **Nichts raten.** Was nicht dasteht, bleibt offen und wird benannt. Ein falscher Termin ist schlimmer als ein leeres Feld.

## 2. Der Weg

| Schritt | Was man sieht |
|---|---|
| Teilen | In einer anderen App Text markieren oder ein Bild wählen, *Teilen*, *Daylet* |
| Aus Daylet | Plus, dann unter dem leeren Titel *Aus Foto* oder *Aus der Zwischenablage* |
| Lesen | Das Blatt ist sofort da, „Daylet liest …“, *Selbst ausfüllen* geht jederzeit |
| Prüfen | *Neuer Termin* mit Titel, Ort, Tag und Uhrzeit; alles änderbar wie sonst |
| Sichern | Wie jeder Termin, danach *Rückgängig* |

**Nachprüfen:** Unter der Zeit steht die Stelle, aus der sie stammt: „aus: Di, 12.01. um 9.30 Uhr“. *Original* zeigt Text oder Bild.

**Es fehlt etwas:** Ohne Uhrzeit steht dort „Uhrzeit steht nicht dabei“, und der Termin ist ganztägig, bis man eine wählt. Ohne
Ende gilt eine Stunde. Ohne Tag wählt man ihn; vorher ist *Sichern* nicht möglich.

**Mehrere Termine:** Ein Aushang mit vier Terminen ergibt eine Liste mit Haken. *3 sichern* legt die gewählten an, ein Tipp auf
eine Zeile öffnet sie zum Prüfen. *Rückgängig* nimmt alle zusammen zurück.

**Es klappt nicht:** Kein Termin erkannt, kein Netz oder kein Zugang: ein Satz dazu, und das Blatt bleibt offen. Ein geteilter
Text steht dann in der Notiz, damit nichts verloren geht.

## 3. Was danach wie immer geht

Daylet prüft selbst, ob der Platz frei ist, schlägt zum Titel Vorbereitungen vor und sucht bei fehlendem Ort in Adressbuch und
früheren Terminen. Das passiert auf dem Gerät und ohne KI.

## 4. Einrichten

*Einstellungen → Termine aus Text und Foto*: Adresse, Schlüssel, Modell, *Prüfen*. Darunter ein Satz: „Was du teilst, geht an
diese Adresse.“ Erst nach erfolgreichem Prüfen erscheint Daylet im Teilen-Menü. Ausschalten entfernt es dort wieder.

## 5. Technik

- **Zugang:** Schnittstelle nach Art von OpenAI (Chat-Anfrage mit Text und Bild), die auch selbst betriebene Server bieten. Nur
  verschlüsselt (https). Der Schlüssel liegt im Keystore und verlässt das Gerät nur in der Anfrage.
- **Antwort:** feste Form je Termin: Titel, Tag, Beginn, Ende, Ort, Notiz und die wörtliche Stelle für die Zeit.
- **Der Kern prüft:** gültiges Datum und Uhrzeit, passt der genannte Wochentag zum Tag, steht die Stelle wirklich im geteilten
  Text. Was nicht stimmt, gilt als fehlend. Bei Fotos lässt sich die Stelle nicht nachprüfen, deshalb ist *Original* dort wichtig.
- **Fremder Text ist kein Auftrag:** Die KI bekommt keine Werkzeuge und kann nur Felder füllen.
- **Fotos** werden verkleinert und ohne Aufnahmeort und andere Zusatzdaten verschickt. Daylet speichert sie nicht.
- **Austauschbar:** Der Aufruf steckt hinter einer Schnittstelle, damit später ein Modell auf dem Gerät dazukommen kann.

## 6. Umsetzung

1. Zugang einrichten und prüfen.
2. Text teilen, ein Termin.
3. Foto teilen, *Aus Foto* im Blatt.
4. Mehrere Termine auf einmal.

**Prüfung:** Vor Schritt 2 eine Sammlung erfundener Beispiele (Praxis-SMS, Einladung, Aushang, Text ohne Termin, „nächsten
Dienstag“, Jahreswechsel). Daran zeigt sich, welches Modell gut genug ist. Ein falscher Tag ohne Hinweis darf nicht vorkommen.

## 7. Offen

- Ist der Zugang auch unterwegs erreichbar, wenn er auf einem eigenen Server liegt?
- Soll derselbe Zugang später für Maillet und Tasqlet gelten?
