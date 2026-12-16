# Daylet – Beschreibung der App (erster Entwurf)

Stand: 2026-12-16 · Grundlage: [vision.md](vision.md) und der Clickdummy in `.scratch/clickdummy/`
Status: erste Fassung, offene Punkte am Ende markiert · Umsetzung: [umsetzung.md](umsetzung.md)

Entschieden 2026-12-16: Desktop schaltet zwischen Tag und Woche um (keine Seitenleiste mehr);
Android zieht die Woche auf und zoomt mit zwei Fingern; Vorbereitungen haben kein Notizfeld;
*↑ Heute* ist ein Vorsatz, keine Frist; das Widget ist zurückgestellt.

---

## 1. Was Daylet ist

Daylet ist ein ruhiger Tagesbegleiter für Android und den Linux-Desktop. Es liest Termine und
Geburtstage aus dem Kalender und dem Adressbuch (CalDAV/CardDAV) und zeigt zu jedem kommenden
Ereignis, was vorher noch zu tun ist: die **Vorbereitungen**. Offene Vorbereitungen sind der
**Schatten** des Ereignisses. Wer sie abhakt, macht den Schatten kleiner, bis er verschwindet.
Was weder durch Termine noch durch Schatten belegt ist, zeigt Daylet als **Sonne**: freie Zeit.

Daylet ist kein Kalender und keine Aufgabenverwaltung. Es ersetzt den System-Kalender nicht,
sondern verweist auf ihn. Eine Vorbereitung ist eine Zeile mit einem Haken.

## 2. Die Hauptansicht

Daylet hat **eine** Hauptansicht. Die drei Perspektiven der Vision (TODAY, AHEAD, SUNSHINE) sind
darin keine Tabs, sondern drei Zonen von oben nach unten:

| Zone | Leitfrage | Inhalt |
|---|---|---|
| **Sonnenband** (oben) | Wie viel freie Zeit bleibt? | Tageslicht-Balken und ein Satz zum Tag |
| **Heute** (Mitte) | Was ist heute wichtig? | Termine des Tages und die Vorbereitungen, die heute dran sind |
| **Voraus** (unten) | Was wirft noch Schatten? | Kommende Ereignisse mit ihren offenen Vorbereitungen |

### Kopfzeile

Wie bei Maillet: links das Wortzeichen **DAYLET** mit Lupe (Klick öffnet die Suche; in
Unteransichten wird daraus ein Zurück-Pfeil), rechts das Menü. Auf dem Desktop sitzt in der Mitte
die **Tagesauswahl** der Woche: Kalenderwoche, sieben Tage als schlichter Text ohne Hintergrund
und ohne Kacheln, darunter je Tag eine dünne Sonnenlinie (Länge = freie Zeit) und ein Punkt, wenn
an dem Tag Schatten liegen. Der gewählte Tag ist nur kräftiger geschrieben. Auf Android steht die
Wochenleiste unter der Kopfzeile im Sonnenband.

### Sonnenband

- Ein waagrechter **Tageslicht-Balken** von morgens bis abends in Sonnenfarbe. Termine sind darin
  als dunklere Blöcke eingezeichnet, heute markiert ein Strich die aktuelle Uhrzeit.
- Liegen am Tag offene Schatten, legt sich ein leichter grauer Schleier über den Balken. Sind alle
  erledigt, ist er wieder klar.
- Darunter ein Satz statt einer Zahl: *„Freier Nachmittag ab 16 Uhr · noch 2 Schatten offen.“*
  Sonne wird als Gefühl beschrieben, nicht in Stunden gemessen, und nicht als Lücke, die gefüllt
  werden soll.

### Heute

- Die Termine des Tages als ruhige Liste (Uhrzeit, Titel); vergangene sind blasser.
- Darunter die Vorbereitungen, die heute dran sind: je eine Zeile mit Haken, dahinter klein, zu
  welchem Ereignis sie gehört.
- Ohne Vorbereitungen: *„Keine Vorbereitungen für heute.“* Mehr nicht.

### Voraus

- Jedes kommende Ereignis mit Vorbereitungen ist eine Gruppe: Titel, Datum, Anzahl offener Punkte.
- Links an der Gruppe eine senkrechte Linie: **grau, solange Schatten offen ist, sonnenfarben, wenn
  alles erledigt ist.** Das Ereignis bleibt stehen, nur sein Schatten verschwindet.
- Mit **+** am Ereignis ergänzt man eine Vorbereitung direkt in der Zeile.
- Mit **↑ Heute** an einer Vorbereitung nimmt man sie sich für heute vor. Das ist ein Vorsatz,
  keine Frist: Was heute dran sein soll, steht unter *Heute*; alles andere darf warten und bleibt
  ruhig unter *Voraus*.

## 3. Vorschläge

Erkennt Daylet ein Ereignis, zu dem ein Typ passt (etwa einen Geburtstag aus dem Adressbuch),
erscheint oben in der Liste **eine** Vorschlagskarte:

- worum es geht und wann (*„Leas Geburtstag, Sa 19.12.“*),
- **warum** Daylet das vorschlägt (*„erkannt über Kontakte“*),
- die Vorbereitungen des Typs zum An- und Abwählen,
- **Übernehmen** oder **Ignorieren** (mit Rückgängig).

Ohne Zustimmung entsteht nichts. Lieber ein Vorschlag zu wenig als einer zu viel.

## 4. Eine Vorbereitung im Detail

Ein Klick auf eine Vorbereitung öffnet ein kleines Blatt (Android: von unten, Desktop: mittig):

- Haken, Titel, zugehöriges Ereignis und Typ,
- **Für heute vornehmen** / **Zurück nach Voraus legen**,
- **In Tasqlet planen**, wenn die Vorbereitung mehrere Schritte braucht. Daylet zeigt danach
  weiter nur die eine Zeile mit einem Tasqlet-Hinweis; ist die Aufgabe in Tasqlet erledigt, wird
  der Haken in Daylet gesetzt,
- **Termin im System-Kalender öffnen**,
- **Entfernen** (mit Rückgängig).

## 5. Typen

Ein Typ ist eine Art von Ereignis mit ihren üblichen Vorbereitungen („Reise → Tickets prüfen,
Koffer packen“). Es gibt drei Wege zu einem Typ:

1. **Im Vorbeigehen:** Hat man einem Ereignis ohne Typ eine Vorbereitung gegeben, fragt Daylet
   leise: *„Für jeden ‚Jahresabschluss-Essen‘ merken?“* Ein Klick macht daraus einen Typ.
2. **Aus dem Katalog:** Unter *Menü → Typen & Katalog* stehen die eigenen Typen und darunter der
   Katalog aus `bespex/Data`. **Übernehmen** kopiert einen Katalog-Typ in die eigenen.
3. **Beim Hinzufügen:** Wählt man über *+ Vorbereitung* einen Kalendertermin aus, bietet Daylet
   einen passenden Typ an oder nimmt eine frei getippte Vorbereitung.

Eigene Typen zeigen ihre Erkennungsmerkmale (Stichworte, Kontakte) und ihre Vorbereitungen als
kleine Marken, die man entfernen oder ergänzen kann.

## 6. Suche

Klick auf das Wortzeichen öffnet die Suche über Vorbereitungen, Ereignisse und Typen. Ein Treffer
führt zum Tag des Ereignisses. Esc oder der Zurück-Pfeil führt zur Hauptansicht.

## 7. Plattformen

### Wochen-Sonnenbild

Die ganze Woche als sieben Tageslicht-Balken untereinander: je Tag die Termine als dunklere
Blöcke, ein grauer Schleier bei offenen Schatten, darunter der Satz zum Tag und die Zahl der
Schatten. Vergangene Tage sind grau. Ein Klick oder Tipp auf einen Tag öffnet ihn. Es ist kein
Kalenderraster, sondern Daylets eigene Sicht aus Sonne und Schatten.

**Vergangene Tage** zeigen nur noch ihre Termine. Vorbereitungen vergangener Ereignisse, erledigt
oder nicht, löscht Daylet am Folgetag; es gibt kein Archiv.

### Desktop (Linux)

- Daylet lebt im **Tray**, neben Maillet und Tasqlet. Das Tray-Symbol ist eine Sonne auf
  Sonnenfarbe; ein kleiner Punkt zeigt, ob heute noch Schatten offen ist.
- Ein Klick öffnet ein **Popover mit einer Spalte** (etwa 600 px breit): Sonnenband, Heute und
  Voraus. *Heute* hat den ganzen Raum.
- **Umschaltung Tag/Woche:** Ein Klick auf „KW 51“ in der Tagesauswahl schaltet das Popover auf das
  Wochen-Sonnenbild um; die KW ist dann sonnenfarben unterstrichen. Ein Klick auf einen Tag (in der
  Woche oder in der Tagesauswahl) oder Esc führt zurück zum Tag.
- Wege durch die Tage: nur Tagesauswahl, Wochenumschaltung und *Heute*, wenn ein anderer Tag
  gewählt ist.
- Unten eine Statusleiste wie bei Maillet: Verbindungsstatus (CalDAV), *+ Vorbereitung*,
  Tastaturhinweis.

### Android

- Eine Spalte: Kopfzeile, Sonnenband mit Wochenleiste, darunter Vorschlag, Heute, Voraus und am
  Ende *Vorbereitung zu einem Termin hinzufügen*.
- **Woche aufziehen:** Unter dem Sonnenband sitzt ein Griff. Nach unten ziehen oder Tippen
  (auch auf „KW 51“) lässt die Wochenleiste zum Wochen-Sonnenbild wachsen; nach oben schieben
  klappt sie wieder ein.
- **Zoomen:** Zwei Finger zusammenziehen zeigt die Woche, auseinanderziehen den Tag.
- **Wischen:** seitlich über den Tag wechselt zum vorigen oder nächsten Tag.
- Keine untere Navigationsleiste; alles Weitere über Menü und Suche.
- Ein **Homescreen-Widget** ist bewusst zurückgestellt.

### Gemeinsam

- Hell und Dunkel nach den be-spex-Regeln; Akzentfarbe ist ein warmes Sonnen-Gold
  (hell `#c97b08`, dunkel `#f0a82e`). Schatten erscheinen in kühlem Grau.
- Keine Benachrichtigungen, keine Zähler-Plaketten, keine Fortschrittsanzeigen, keine
  Belohnungen.

## 8. Offen

- **Vorlauf:** Ob eine Vorbereitung auch von selbst unter *Heute* erscheinen soll, wenn sie sonst
  zu spät käme (Vorlauf je Vorbereitung im Typ, z. B. „Tonne rausstellen: am Vorabend“), oder ob
  das allein der Vorsatz *↑ Heute* regelt.
- **Einstellungen:** CalDAV/CardDAV einrichten, welche Kalender für Schatten und Sonne zählen.
- **Widget:** bewusst zurückgestellt.
