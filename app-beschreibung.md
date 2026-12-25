# Daylet – Beschreibung der App (erster Entwurf)

Stand: 2026-12-17 · Grundlage: [vision.md](vision.md) und der Clickdummy in `.scratch/clickdummy/`
Status: erste Fassung, offene Punkte am Ende markiert · Umsetzung: [umsetzung.md](umsetzung.md)

Entschieden 2026-12-16: Desktop schaltet zwischen Tag und Woche um (keine Seitenleiste mehr);
Android zieht die Woche auf und zoomt mit zwei Fingern; Vorbereitungen haben kein Notizfeld;
*↑ Heute* ist ein Vorsatz, keine Frist; das Widget ist zurückgestellt.

Entschieden 2026-12-17: *Heute* zeigt, was heute sein muss, *Voraus*, was heute schon ginge (§2,
*Wann eine Vorbereitung dran ist*); Menü und Einstellungen: §8. Beides ist im Clickdummy zu
sehen. Die Regeln dürfen sich in der Benutzung noch ändern.

Entschieden 2026-12-18: Daylet soll die Kalender-App ersetzen und erinnert deshalb an Termine
([benachrichtigungen.md](benachrichtigungen.md)). Termine anlegen und ändern kann es noch nicht.

---

## 1. Was Daylet ist

Daylet ist ein ruhiger Tagesbegleiter für Android und den Linux-Desktop. Es liest Termine und
Geburtstage aus dem Kalender und dem Adressbuch (CalDAV/CardDAV) und zeigt zu jedem kommenden
Ereignis, was vorher noch zu tun ist: die **Vorbereitungen**. Offene Vorbereitungen sind der
**Schatten** des Ereignisses. Wer sie abhakt, macht den Schatten kleiner, bis er verschwindet.
Was weder durch Termine noch durch Schatten belegt ist, zeigt Daylet als **Sonne**: freie Zeit.

Daylet soll die Kalender-App ersetzen (entschieden 2026-12-18). Noch liest es Termine nur; zum
Anlegen und Ändern braucht man bis dahin den System-Kalender. Eine Aufgabenverwaltung ist es nicht:
Eine Vorbereitung ist eine Zeile mit einem Haken.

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
Unteransichten wird daraus ein Zurück-Pfeil), rechts am Desktop das Menü, am Handy das Datum. Auf dem Desktop sitzt in der Mitte
die **Tagesauswahl** der Woche: Kalenderwoche, sieben Tage als schlichter Text ohne Hintergrund
und ohne Kacheln, darunter je Tag eine dünne Sonnenlinie (Länge = freie Zeit) und ein Punkt, wenn
an dem Tag Schatten liegen. Der gewählte Tag ist nur kräftiger geschrieben. Auf Android steht die
Wochenleiste unter der Kopfzeile im Sonnenband. Dort steht oben das Datum; ein Tipp darauf öffnet den
Monat, um einen beliebigen Tag zu wählen ([benutzerfuehrung.md](benutzerfuehrung.md) §9).

### Sonnenband

- Ein waagrechter **Tageslicht-Balken** von morgens bis abends in Sonnenfarbe. Termine sind darin
  als dunklere Blöcke eingezeichnet, heute markiert ein Strich die aktuelle Uhrzeit.
- Liegen am Tag offene Schatten, legt sich ein leichter grauer Schleier über den Balken. Sind alle
  erledigt, ist er wieder klar.
- Darunter ein Satz statt einer Zahl: *„Freier Nachmittag ab 16 Uhr · noch 2 Schatten offen.“*
  Sonne wird als Gefühl beschrieben, nicht in Stunden gemessen, und nicht als Lücke, die gefüllt
  werden soll.

### Frei und weg

Urlaub, Reise oder Schulferien stehen als ganztägige oder mehrtägige Einträge im Kalender. „Urlaub“
sagt dabei weder, ob man frei hat, noch, ob man weg ist. Daylet rät nicht, es fragt beides getrennt:
**Ich habe frei** und **Ich bin weg**. Beides, eins oder keins davon kann stimmen (Urlaubsreise, Urlaub
zu Hause, Dienstreise, Schulferien).

- Gefragt wird am Chip des Termins (§3), ab zwei Wochen vor dem Beginn, ohne Vorauswahl. Es geht um Einträge über
  mehrere Tage (mit Uhrzeit: ab 24 Stunden) und um einzelne ganze Tage, deren Titel nach Urlaub klingt. Der Titel
  entscheidet nur, ob Daylet fragt, nie die Antwort.
- Die Antwort gilt **nur für diesen einen Eintrag**, nicht für andere mit demselben Titel. Solange sie
  fehlt, bleibt alles wie ohne sie.
- **Frei:** Unter den freien Tagen liegt in der Wochenleiste eine Klammer in Petrol (`--dl-free`), über
  das Wochenende und den Wochenwechsel hinweg. Der Eintrag nimmt keine Sonne, auch wenn er Uhrzeiten hat.
- **Weg:** Was in eine Reise fällt und Vorbereitungen hat, steht ab drei Tagen vor der Abfahrt unter
  *Voraus*, mit dem Hinweis „während du weg bist“. Daylet formuliert die Vorbereitung nicht um.
- Ändern lässt sich die Antwort jederzeit am selben Chip („Reise · frei · weg“), im Tag wie im Blatt des Termins. Beim
  Anlegen erscheinen die beiden Fragen nur bei ganztägigen und langen Terminen.
- **Kalender pausieren:** Welche Termine Arbeit sind, weiß Daylet nicht. Je Kalender gibt es den Schalter
  *Pausieren, wenn ich frei habe*. Termine mit Uhrzeit aus diesen Kalendern sind dann blass und
  durchgestrichen, nehmen keine Sonne und erinnern nicht.

### Heute

- Die Termine des Tages als ruhige Liste (Uhrzeit, Titel); vergangene sind blasser. Mehrtägige stehen an
  jedem ihrer Tage.
- Darunter die Vorbereitungen, die heute dran sind: je eine Zeile mit Haken, dahinter klein, zu
  welchem Ereignis sie gehört.
- Ohne Vorbereitungen: *„Keine Vorbereitungen für heute.“* Mehr nicht.
- Android: Unter dem Titel stehen Ende und Ort, die Vorbereitungen stehen unter ihrem Termin. Was heute für
  ein späteres Ereignis dran ist, steht für sich, mit dem Ereignis darunter. Leere Zonen entfallen ohne
  Hinweis. Ein Tipp auf einen Termin zeigt ihn. Der Desktop folgt.

### Voraus

- Ein kommendes Ereignis steht hier erst, **wenn sein Schatten den Tag erreicht**: sobald der Vorlauf
  einer seiner Vorbereitungen begonnen hat oder man sich eine davon vorgenommen hat (entschieden
  2026-12-18). Ein Geburtstag im Februar mit *ab 1 Woche vorher* erscheint also erst eine Woche
  vorher. So bleibt der Tag ruhig; im besten Fall steht dort nichts.
- Auch ein Termin, zu dem Daylet etwas fragt, steht hier, sobald die Frage fällig ist (§3), selbst ohne Vorbereitungen.
- Was am gezeigten Tag dran ist, steht nur unter *Heute*, nicht noch einmal hier.
- Jedes solche Ereignis ist eine Gruppe: Titel, Datum, Anzahl offener Punkte.
- Links an der Gruppe eine senkrechte Linie: **grau, solange Schatten offen ist, sonnenfarben, wenn
  alles erledigt ist.** Das Ereignis bleibt stehen, nur sein Schatten verschwindet.
- Mit **+** am Ereignis ergänzt man eine Vorbereitung direkt in der Zeile; auf Android im Blatt des Termins.
  Dort steht links statt der Linie der Tag.
- Mit **↑ Heute** an einer Vorbereitung nimmt man sie sich für heute vor. Das ist ein Vorsatz,
  keine Frist: Was heute dran sein soll, steht unter *Heute*; alles andere darf warten und bleibt
  ruhig unter *Voraus*.
- Hinter einer Vorbereitung steht klein, wann sie dran ist: *„jetzt möglich“*,
  *„für Do 17.“* oder der Vorlauf (*„ab 3 Tagen vorher“*). Ohne Vorlauf steht dort nichts.

### Wann eine Vorbereitung dran ist

Die beiden Zonen sagen zwei verschiedene Dinge: **Heute** heißt *„heute muss das sein“*,
**Voraus** heißt *„heute könntest du schon“*.

Jede Vorbereitung hat einen **Vorlauf**: *am Tag* (Vorgabe), *am Vortag*, *ab 3 Tagen vorher*
oder *ab 1 Woche vorher*. Mehr Stufen gibt es nicht, ein Kalender zum Auswählen fehlt mit Absicht.

1. **Heute** stehen die offenen Vorbereitungen
   - der Ereignisse von heute,
   - der Ereignisse von morgen, sofern ihr Vorlauf mindestens einen Tag beträgt („Tonne an die
     Straße stellen“ am Mittwoch, wenn die Müllabfuhr am Donnerstag kommt),
   - und alles, was man sich für heute vorgenommen hat (*↑*).
2. **Voraus** steht alles Weitere. Hat der Vorlauf schon begonnen, steht dahinter *„jetzt
   möglich“*: Ein Geschenk *ab 1 Woche vorher* für einen Geburtstag am Samstag ist ab dem
   Samstag davor möglich und steht erst am Freitag unter *Heute*.
3. **Was offen bleibt, rutscht mit:** Ein nicht erledigter Vorsatz steht am nächsten Tag wieder
   unter *Heute*, bis zum Ereignis. Wer ihn nicht mehr will, legt ihn mit *↓* zurück nach
   *Voraus*.
4. Erledigte Vorbereitungen bleiben abgehakt an ihrem Tag stehen.

Der Vorlauf kommt aus dem **Typ**: Unter *Typen* steht er klein neben jeder Vorbereitung, ein
Klick schaltet ihn weiter. Im Blatt einer Vorbereitung (§4) lässt er sich für dieses eine
Ereignis ändern; der Typ bleibt dabei, wie er ist. Bei frei getippten Vorbereitungen ist *am Tag*
vorgewählt. *Als Typ merken* übernimmt die Vorläufe mit.

## 3. Der Chip am Termin

Hat Daylet zu einem Termin etwas zu fragen oder anzubieten, trägt er **einen** Chip mit kleinem Pfeil. Gibt es nichts
Besonderes zu tun, trägt er keinen. Karten über der Liste, die Termine verdrängen, gibt es dafür nicht (entschieden
2026-12-25).

- **Gestrichelt: Daylet fragt.** *„Reise?“*, wenn ein Typ passt, *„Frei oder weg?“* ohne Typ. Ein Tipp oder Klick zeigt
  alle Fragen auf einmal: warum Daylet fragt (*„erkannt am Wort ‚Reise‘“*), *frei* und *weg* ohne Vorauswahl und die
  Vorbereitungen des Typs zum Abwählen. *Stimmt so* übernimmt alles, *Passt nicht* lässt den Typ weg. Ohne Typ heißt der
  eine Knopf *Fertig* oder, solange nichts gewählt ist, *Nichts davon*.
- **Gefüllt in Petrol: geklärt.** *„Reise · frei · weg“*, *„Arzttermin“*. Dahinter stehen die Funktionen, die zu diesem
  Termin gehören, und nur diese:

| Wann | Funktion |
|---|---|
| frei oder weg | beides ändern; andere Termine in dieser Zeit ansehen |
| frei | die Kalender wählen, die dann ruhen |
| Termin mit Ort | Route |
| bestätigter Typ, und die Kontakte kennen die Person oder Praxis | anrufen, schreiben |
| bestätigter Typ mit Uhrzeit, kein Geburtstag, keine Serie | Folgetermin |
| Geburtstag | Zeit zum Feiern finden (*Frei* am Handy, Planer am Desktop) |
| Typ bestätigt | *Passt nicht* nimmt ihn zurück |

- **Anrufen und schreiben:** Passt genau ein Weg, steht der Name da (*„Dr. Berg anrufen“*); bei mehreren wählt man, bei
  keinem fehlt die Funktion. Bei Geburtstagen aus den Kontakten ist es diese Person, sonst entscheiden Titel und Ort des
  Termins. Passen mehr als fünf Personen gleich gut, bietet Daylet niemanden an. Das Handy öffnet die Telefon- oder
  Mail-App mit Nummer oder Adresse; der Desktop zeigt und kopiert die Nummer und öffnet das Mailprogramm. Daylet ruft
  nie selbst an und verschickt nichts. Die Kontakte werden dafür gelesen, wenn der Chip aufgeht, und nicht behalten.
- **Folgetermin:** in 4 Wochen, 3 Monaten, 6 Monaten, 1 Jahr (derselbe Wochentag) oder an einem eigenen Tag, gezählt ab
  heute, wenn der Termin vorbei ist. Es öffnet sich das Blatt für einen neuen Termin mit Titel, Ort, Uhrzeit und Kalender
  des alten; eingetragen wird er erst mit *Sichern*.

An vergangenen Terminen ist der Chip so blass wie der Termin.

Jede Antwort hat *Rückgängig*. Am Handy öffnet der Chip ein Blatt von unten, am Desktop ein kleines Menü direkt am Chip,
auch ganz mit der Tastatur (↑/↓ wählt den Termin, Leertaste öffnet, Buchstaben lösen Funktionen aus).

Nach einem Typ wird erst gefragt, wenn sein längster Vorlauf begonnen hat, also dann, wenn der Termin auch unter
*Voraus* stünde; nicht Monate im Voraus (entschieden 2026-12-18). Ohne Zustimmung entsteht nichts. Lieber eine Frage zu
wenig als eine zu viel.

## 4. Eine Vorbereitung im Detail

Ein Klick auf eine Vorbereitung öffnet ein kleines Blatt (Android: von unten, Desktop: mittig):

- Haken, Titel, zugehöriges Ereignis und Typ,
- **Vorlauf** als vier kleine Schalter (*am Tag*, *am Vortag*, *ab 3 Tagen vorher*, *ab 1 Woche
  vorher*),
- **Für heute vornehmen** / **Zurück nach Voraus legen**,
- **In Tasqlet planen**, wenn die Vorbereitung mehrere Schritte braucht. Daylet zeigt danach
  weiter nur die eine Zeile mit einem Tasqlet-Hinweis; ist die Aufgabe in Tasqlet erledigt, wird
  der Haken in Daylet gesetzt,
- **Termin ansehen**,
- **Entfernen** (mit Rückgängig).

Gebaut (2026-12-25) auf beiden Geräten, bis auf den Typ und *In Tasqlet planen*. Der Titel lässt sich dort ändern.
Den Vorlauf wählt man auch schon beim Eintippen einer Vorbereitung; vorgewählt ist *am Tag*.

### Wenn der Termin woanders verschoben wird

- **Vorbereitungen ziehen mit**, wenn sicher ist, wohin: bei einem einzelnen Termin und bei einem einzeln
  verschobenen Tag einer Serie.
- **Sonst fragt Daylet**, etwa wenn eine ganze Serie den Wochentag wechselt: *„Yoga ist am Di 29. Dez nicht mehr im
  Kalender. Vorbereitet war: Matte.“* Zur Wahl stehen *Mitnehmen* zum nächstgelegenen Tag und *Entfernen*. Die Frage
  steht als einzige Karte über der Liste, weil sonst Vorbereitungen verloren gehen, und bleibt bis zu einer Woche nach dem alten Tag.
- Ist der Termin gelöscht, fragt Daylet nicht; seine Vorbereitungen erscheinen nicht mehr.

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
kleine Marken, die man entfernen oder ergänzen kann. Jede Marke zeigt ihren Vorlauf; ein Klick
darauf schaltet ihn weiter.

## 6. Suche

Klick oder Tipp auf das Wortzeichen öffnet die Suche, am Desktop auch Strg+F. Gebaut (2026-12-25) auf beiden Geräten.

- **Gesucht wird** beim Tippen, ab zwei Buchstaben, in Titel und Ort der Termine, in ihren Vorbereitungen und in den
  eigenen Typen. Jedes Wort muss vorkommen. Umlaute und Großschreibung zählen nicht; ein kleiner Tippfehler zählt nur,
  wenn sonst nichts passt.
- **Ergebnis:** erst *Kommend*, dann *Vergangen*, jeweils das Nächstliegende zuerst, zuletzt *Typen*. Eine Serie steht
  einmal da: mit dem nächsten Termin und „zuletzt …“, oder mit dem letzten, wenn sie vorbei ist.
- **Ein Treffer** führt zum Tag und hebt den Termin hervor, ein Typ zu seiner Stelle unter *Typen & Katalog*.
- **Zeitraum:** zwei Jahre zurück, ein Jahr voraus. Was der Tag schon kennt, ist sofort da; der Rest wird beim Öffnen
  gelesen, bleibt auf dem Gerät und nur im Speicher. Lässt sich nicht alles lesen, sagt die Suche es.
- Vorbereitungen vergangener Termine werden aufgeräumt und sind deshalb nicht zu finden.
- Filter und gespeicherte Suchen gibt es mit Absicht nicht. Esc oder der Zurück-Pfeil führt zur Hauptansicht.

## 7. Plattformen

### Wochenliste

Die Kalenderwoche Mo–So als Liste im Stil eines Kalenderblatts: links je Tag der Wochentag klein,
der Tag groß und ein Punkt bei offenen Schatten, heute sonnenfarben. Rechts die Termine des Tages,
ganztägige zuerst, mit einem Strich in der Farbe ihres Kalenders (Geburtstage sonnenfarben), der
Uhrzeit und der Zahl offener Vorbereitungen. Dazwischen die freien Stücke des Tages („frei bis 11“,
„frei 12:40–14:30“, „den ganzen Tag frei“): nur im Tagesrahmen, ab einer Stunde und nur von jetzt an.
Heute zeigt eine Linie mit der Uhrzeit, wo man gerade steht; vorbei Gegangenes ist blasser,
vergangene Tage ebenso. Ein Klick oder Tipp auf einen Tag öffnet ihn; wischen oder ‹ › wechselt die
Woche. Die Wochenliste hat kein Raster; den Monat zeigt die Zoomstufe M. Später kann ein Tipp auf ein freies Stück
dort einen Termin anlegen.

**Vergangene Tage** zeigen nur noch ihre Termine. Vorbereitungen vergangener Ereignisse, erledigt
oder nicht, löscht Daylet am Folgetag; es gibt kein Archiv.

### Desktop (Linux)

- Daylet lebt im **Tray**, neben Maillet und Tasqlet. Das Tray-Symbol ist eine Sonne auf
  Sonnenfarbe; ein kleiner Punkt zeigt, ob heute noch Schatten offen ist.
- Ein Klick öffnet ein **Popover mit einer Spalte** (etwa 600 px breit): Sonnenband, Heute und
  Voraus. *Heute* hat den ganzen Raum.
- **Umschaltung Tag/Woche:** Ein Klick auf „KW 51“ in der Tagesauswahl schaltet das Popover auf das
  die Wochenliste um; die KW ist dann sonnenfarben umrandet. Sie ist eine kleine umrandete Schaltfläche
  in einer Zeile, damit sie nicht wie ein achter Tag aussieht. Ein Klick auf einen Tag (in der Woche
  oder in der Tagesauswahl) oder Esc führt zurück zum Tag.
- Wege durch die Tage: nur Tagesauswahl, Wochenumschaltung und *Heute*, wenn ein anderer Tag
  gewählt ist.
- Unten eine Statusleiste wie bei Maillet: Verbindungsstatus (CalDAV), *+ Vorbereitung*,
  Tastaturhinweis.

### Android

- Eine Spalte: Kopfzeile, Sonnenband mit Wochenleiste, darunter Heute und Voraus. Der Kopf nennt immer den gewählten Tag, das Band
  darunter die Woche, den Monat oder den Abstand zu heute; nichts steht doppelt.
- **Leiste unten** wie bei Tasqlet und Maillet: in der Mitte das runde Plus, rechts davon *Typen* (Typen &
  Katalog) und *Einstellungen*, links *Tag* (führt immer zu heute) und *Frei*. Ein Punkt an
  *Einstellungen* zeigt, dass Daylet die Kalender nicht lesen darf.
- **Frei** („Wann passt es?“) zum Planen: eine Liste freier Zeiten, kein Kalender. Oben wählt man Tageszeit (*Morgen*,
  *Nachmittag*, *Abend*, *Ganzer Tag*), Dauer, *Nur Wochenende* und ab wann gesucht wird. Auf
  Wunsch schlägt man anderen mehrere Zeiten vor, teilt sie als Text und trägt die Antworten ein. Details:
  [benutzerfuehrung.md](benutzerfuehrung.md#frei-am-handy).
- Das **Plus** legt einen Termin an. Ansehen, verschieben, bearbeiten und löschen:
  [benutzerfuehrung.md](benutzerfuehrung.md).
- **Woche aufziehen:** Unter dem Sonnenband sitzt ein Griff. Nach unten ziehen oder Tippen
  (auch auf „KW 51“) lässt die Wochenleiste zur Wochenliste wachsen; nach oben schieben
  klappt sie wieder ein.
- **Zoomen:** Zwei Finger zusammenziehen zeigt die Woche, auseinanderziehen den Tag.
- **Wischen:** seitlich über den Tag wechselt zum vorigen oder nächsten Tag.
- Ein **Homescreen-Widget** ist bewusst zurückgestellt.

### Gemeinsam

- Hell und Dunkel nach den be-spex-Regeln; Akzentfarbe ist ein warmes Sonnen-Gold
  (hell `#c97b08`, dunkel `#f0a82e`). Schatten erscheinen in kühlem Grau.
- Erinnerungen an Termine, einstellbar und sonst ruhig ([benachrichtigungen.md](benachrichtigungen.md)).
- Keine Zähler-Plaketten, keine Fortschrittsanzeigen, keine Belohnungen.

## 8. Menü und Einstellungen

Am Desktop hat das Menü **drei Seiten**, eine je Anlass. Jede öffnet sich als Unteransicht wie die Suche,
auch im Popover. Am Handy stehen sie in der Leiste unten: *Typen* als eigene Ansicht, alles andere unter
*Einstellungen*, gegliedert wie bei Maillet: eine Übersicht mit *Verbindungen*, *Benachrichtigungen* und
*Darstellung*, jede Zeile mit ihrem Stand („Beide Kalender zählen“, „Termine 15 Minuten vorher“); ein Tipp
öffnet die Seite, das Logo führt zurück. Jeder Abschnitt zeigt mit einer
kleinen Marke, ob er auf **allen Geräten** gilt (abgeglichen über die Daylet-Liste) oder **nur
hier**.

| Seite | Abschnitt | Inhalt | Gilt |
|---|---|---|---|
| **Verbindungen** | Konto | Desktop: CalDAV/CardDAV-Konto (Adresse oder Anbieter, Anmeldung). Android: Hinweis, dass Kalender und Kontakte vom Handy kommen (DAVx⁵), dazu der *Abgleich mit dem Desktop* (Code scannen oder Zugang eintippen, letzter Abgleich oder was nicht ging, *Trennen*). Desktop: *Handy verbinden* zeigt den Code. Zugangsdaten liegen im Schlüsselbund bzw. Keystore. | nur hier |
| | Kalender, die zählen | Ein Schalter je Kalender, dazu „Geburtstage aus Kontakten“. Was zählt, bekommt Vorschläge und nimmt Sonne. Ganztägige Termine nehmen nie Sonne. | alle Geräte |
| | Pausieren, wenn ich frei habe | Ein Schalter je Kalender, ab Werk aus (§2, *Frei und weg*). | alle Geräte |
| **Einstellungen** | Darstellung und Start | Hell oder Dunkel; am Desktop *Beim Anmelden starten*. | nur hier |
| | Benachrichtigungen | An oder aus, Ton und Sperrbildschirm (Systemeinstellung), Testmeldung. | nur hier |
| | Erinnerungen | Wann Daylet an Termine, ganztägige Termine und Geburtstage erinnert. | alle Geräte |
| | Anzeige | Rahmen für die Sonne (Vorgabe 07:00 bis 22:00, ganze Stunden); ignorierte Vorschläge mit *Zurückholen*. | alle Geräte |
| **Typen & Katalog** | | Eigene Typen und Katalog (§5), dazu *Katalog aktuell halten*. | Typen: alle Geräte; Katalog-Abruf: nur hier |

Am Desktop öffnet auch ein Klick auf „CalDAV · aktuell“ in der Statusleiste die *Verbindungen*.

Die Kalender erkennt Daylet auf beiden Geräten an der Adresse der Sammlung (Android liest sie
über DAVx⁵ am Kalender, siehe umsetzung.md §3.2). So gilt die Auswahl am Handy und am Desktop
gleich. Ein Kalender, den nur das Handy kennt, zählt dort, bis man ihn abschaltet; das gilt nur auf dem Handy.

## 9. Offen

- **Widget:** bewusst zurückgestellt.
