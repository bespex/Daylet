# Daylet: Termine ansehen, anlegen, ändern und löschen

Stand: 2026-12-19 · Status: auf dem Handy gebaut (Schritte 1–5) und im Emulator geprüft, am Desktop gebaut und gegen Radicale geprüft · Grundlage: [app-beschreibung.md](app-beschreibung.md) · Regeln für Zeiten und
Serien: [termine-bearbeiten.md](termine-bearbeiten.md)

Dieser Plan ergänzt das Bedienkonzept aus der App-Beschreibung und ersetzt es nicht. *Heute*, *Voraus*, ↑/↓, Sonnenband, KW
und Griff, Wochenliste, Suche und Leiste bleiben, wie sie sind.

## 1. Was vorher nicht stimmte

- Das Blatt eines Termins ist Ansicht und Formular zugleich. Man sieht nicht, was sich ändern lässt.
- Es gibt keine gemeinsame Kante, und alles wirkt gleich wichtig. Löschen sieht aus wie eine Angabe.
- Vorbereitungen und freie Zeit, also das, was Daylet ausmacht, fehlen im Blatt.
- Im Tag zeigt nichts, dass ein Termin sich antippen lässt. Seine Vorbereitung steht getrennt von ihm.
- Einen beliebigen Tag erreicht man nur wochenweise.

## 2. Regeln, die überall gelten

| Regel | Im Tag und bei Vorbereitungen | Bei Terminen |
|---|---|---|
| **Antippen zeigt, es ändert nicht** | öffnet das Blatt der Vorbereitung | öffnet das Blatt des Termins |
| **Wischen blättert um das, worauf der Finger liegt** | Liste: Tag · Sonnenband: Woche | Woche im Blatt: Woche · Monat: Monat |
| **Ein Chip mit Pfeil bietet etwas an** | gestrichelt fragt er, gefüllt hilft er (app-beschreibung.md §3) | derselbe Chip im Blatt |
| **Das Datum antippen wählt einen Tag** | oben im Kopf | in *Verschieben*, *Bearbeiten* und *Neuer Termin* |
| **Wann etwas gilt** | Daylets eigene Daten sofort | Änderungen im Kalender erst mit *Sichern* |
| **Rückgängig statt Nachfragen** | Entfernen, Antwort am Chip | Sichern, Anlegen, Löschen |
| **Knöpfe** | höchstens einer gefüllt | immer unten, *Sichern* immer rechts, auch über der Tastatur |
| **Zurück** | eine Ebene zurück | ebenso; nach unten wischen schließt das Blatt |

- **Wörter:** Termine werden *gelöscht*, Vorbereitungen *entfernt*. *Dazu* ergänzt eine Vorbereitung, *Stimmt so*
  übernimmt, was am Chip steht, *Sichern* schreibt in den Kalender.
- **Wohin ein Tipp führt:** Im *Tag* und in *Voraus* öffnet ein Termin sein Blatt. Wochenliste, Suche und
  Erinnerung führen wie bisher zum Tag.
- **Daylet sagt nur, was zählt.** Fehlt etwas (Ort, Vorbereitungen, *Voraus*), fehlt auch die Zeile dazu.

## 3. Ansehen

Titel, Zeit, Ort mit *Route*, darunter die Vorbereitungen: abhaken, mit *+ Vorbereitung* ergänzen. Unten zwei Knöpfe,
*Verschieben* und *Bearbeiten*. Eine Notiz steht dabei, wenn es eine gibt.

| Termin | Was anders ist |
|---|---|
| Geburtstag | nur Vorbereitungen, keine Knöpfe |
| schreibgeschützter Kalender | nur Vorbereitungen, keine Knöpfe |
| Einladung von jemand anderem | statt der zwei Knöpfe nur *Erinnerung ändern* |

**Ort vorschlagen:** Fehlt der Ort, sieht Daylet nach, wo ein Termin mit demselben Titel schon war, und sucht im Adressbuch nach
der Person oder Praxis aus dem Titel. „Marktplatz 1?“ steht dann mit *Dazu* im Blatt, auch beim Anlegen und Bearbeiten. Passen
mehrere gleich gut, heißt es *Wählen*. Geschrieben wird auch das erst mit *Sichern*. Adressen bleiben auf dem Gerät; Vornamen
oder Nachnamen allein, die auf viele passen, ergeben keinen Vorschlag.

**Namen vorschlagen** (Handy): Wer im Titel „Kaffee mit Le“ schreibt, sieht darunter bis zu drei passende Kontakte; ein Tipp setzt den ganzen
Namen ein, danach schreibt man weiter. Ebenso bei *Andere fragen*, im Titel und bei *Wer hat geantwortet?*. Nur beim Tippen, ab zwei
Buchstaben, auch über den Nachnamen. Die Namen bleiben auf dem Gerät; ohne Zugriff auf die Kontakte fehlt nur der Vorschlag.

## 4. Verschieben

- **Tag:** in der Woche antippen, zur nächsten wischen oder über das Datum einen beliebigen wählen.
- **Uhrzeit:** den Finger irgendwo auf den Sonnenbalken legen und schieben, in Schritten von 15 Minuten. Die Zeit läuft über
  dem Finger mit. Wer es genau braucht, tippt auf die Uhrzeit.
- **Passt es?** Darunter steht „Passt, da ist frei“ oder „Überschneidet sich mit: Markt“. Sichern geht immer.
- Die Dauer bleibt. Vorbereitungen ziehen mit.
- Liegt der Termin vor 7 oder nach 22 Uhr, wächst der Balken mit. Ganztägige und mehrtägige Termine haben keinen Balken,
  nur den Tag; ihre Länge bleibt.

## 5. Anlegen

Anlegen ist Verschieben mit einem Namen davor.

1. **Plus** in der Mitte der Leiste unten. Es legt immer einen Termin an, von jeder Seite aus.
2. **„Was hast du vor?“** Der Termin liegt schon auf dem nächsten freien Platz des gezeigten Tages und dauert eine Stunde.
   Mit Titel und *Sichern* ist er fertig.
3. **Zurechtrücken** wie beim Verschieben, dazu die Dauer: *30 Min*, *1 Std*, *2 Std*, *Ganztägig*.
4. **Vorbereitung:** Passt der Titel zu einem Typ, steht darunter „Vorher: Versichertenkarte einstecken“ mit *Dazu*. Wer es
   übergeht, wird später am Chip des Termins gefragt.
5. **Mehr angeben** öffnet dieselbe Seite wie *Bearbeiten*, zusätzlich mit Wiederholung und Kalender.

- Solange die Tastatur offen ist, zeigt das Blatt nur Titel, Zeit und Knöpfe.
- Kalender: der zuletzt benutzte, beim ersten Mal wählt man ihn. Schreibgeschützte erscheinen nicht.
- Wiederholung: *nie, täglich, wöchentlich, monatlich, jährlich*.
- Darf Daylet den Kalender nicht lesen, fragt das Plus zuerst nach dem Zugriff.
- Wer mit einem Titel abbricht, kann ihn mit *Rückgängig* zurückholen.

## 6. Bearbeiten

Titel, ganztägig, Beginn, Ende, Ort, Erinnerung, Notiz, am Ende leise *Termin löschen*. *Beginn* und *Ende* haben je Tag und
Uhrzeit; damit gehen auch Termine über Mitternacht und über mehrere Tage.

## 7. Löschen

Ein Tipp auf *Termin löschen* genügt, danach steht 8 Sekunden lang *Rückgängig* da. Das ersetzt die heutige Nachfrage.

- Der Termin verschwindet sofort aus Daylet. Im Kalender löscht Daylet ihn erst, wenn die Frist um ist oder man die App
  verlässt. So kommt er beim Rückgängigmachen unverändert zurück.
- Bei Terminen mit Gästen fragt Daylet vorher, weil sie davon erfahren können.

## 8. Serien

Ändern und Löschen stellen dieselbe Frage, erst am Ende und mit echtem Datum: *Nur Freitag, 18. Dezember* oder *Alle
Freitage*. Geht nur eines von beiden, steht es vor dem Sichern in einem Satz da („Ändert alle Freitage“), ohne Gründe aus der
Technik.

## 9. Einen Tag wählen

Ein Tipp auf das Datum öffnet den Monat. Wischen oder ‹ › blättert, ein Tipp auf „Januar 2027“ zeigt alle Monate des Jahres.
*Heute* führt zurück. Der Strich unter jedem Tag zeigt wie in der Woche, wie viel frei ist. Das ist eine Auswahl und keine
Monatsansicht: Termine stehen dort nicht, der Überblick ist die Wochenliste. Termine liest Daylet 14 Tage zurück und 120
voraus; wer weiter blättert, für den liest es nach.

## 10. Gestaltung

- **Eine Kante:** im Tag links die Zeit, im Blatt links ein Zeichen, daneben alles andere. Rand 20.
- **Drei Schriftgrößen:** Titel 23, Text 16, Nebensache 13. Fett nur für Titel und den gewählten Tag.
- **Gold** ist die Sonne, als Schrift nur für kleine Aktionen wie *Route*, *Dazu* und *↑ Heute*. Werte sind dunkel.
- **Im Tag** stehen Ende und Ort unter dem Titel und die Vorbereitungen unter ihrem Termin. Was heute für einen späteren Tag
  dran ist, steht in *Heute* für sich, mit dem Ereignis darunter.
- Tippflächen sind mindestens 40 hoch.

## 11. Technik

- Freier Platz, Überschneidungen, Balken und Freizeit je Tag rechnet der Kern (`daylet_core::edit`, `daylet_view::edit`).
- Den Ort sucht `daylet_core::place`; `readPlaces` liest frühere Orte (zwei Jahre) und Adressen, wenn ein Blatt aufgeht.
- `EventSheet.kt` hält die Schritte des Blatts, `Days.kt` Woche, Monat und Sonnenbalken, `EventStore.kt` schreibt.
- Ein gelöschter Termin ist bis zum Ablauf der Frist nur ausgeblendet (`DayletApp.hidden`).

## Frei am Handy

*Tag* zeigt, was ist; *Frei* zeigt, was noch geht. Die Seite dient zuerst der eigenen Planung.

- Oben: *Morgen* (8–12), *Nachmittag* (12–18), *Abend* (ab 18) oder *Ganzer Tag*, dazu die Dauer (30 Minuten bis 4 Stunden),
  *Nur Wochenende* und der Zeitraum: *ab jetzt*, in 1, 3, 6 Monaten, in 1 Jahr oder ab einem Monat.
- Darunter nach Wochen jede Lücke, in die die Dauer passt, auch mehrere am Tag. Abends zählt bis 24 Uhr, der Beginn liegt
  spätestens um 21 Uhr.
- Klein darunter steht, was bis zu zwei Stunden davor oder danach kommt, und jeder ganztägige Eintrag. Daylet rät nicht, ob ein
  ganztägiger Eintrag Zeit nimmt; es nennt ihn.
- Ein Tipp öffnet *Neuer Termin* mit Tag, Beginn und Dauer.
- Ohne Zugriff auf die Kalender steht keine Liste da, denn sonst sähe alles frei aus.

**Andere fragen** ist ein Angebot am Rand, kein Teil der eigenen Planung. Zwei Wege führen hinein: *Anderen mehrere
Zeiten vorschlagen* (mit Symbol) über der Liste und *Erst andere fragen, ob es passt* beim neuen Termin (dessen Zeit ist dann schon angehakt).

- Zeiten in der Liste antippen, *Weiter*. Das Blatt fragt, worum es geht; Beginn und Ende jeder Zeit
  lassen sich in der Zeile antippen und auf die Minute stellen. Der Pfeil zeigt den Sonnenbalken, übliche Längen, *Noch eine
  Uhrzeit am selben Tag*, „18–22 Uhr an allen Tagen“ und *Diese Zeit weglassen*. Darunter steht die Nachricht, wie sie hinausgeht. *Teilen* öffnet das Teilen-Menü des Handys; es ist reiner Text mit
  nummerierten Zeiten, die anderen brauchen kein Daylet.
- Die offene Runde steht über der Liste, angebotene Zeiten blass im Tag und als „angeboten“ in der Liste. Sie gelten nicht
  als belegt, lassen sich aber nicht noch einmal anbieten.
- Antworten trägt man selbst ein: Name, dann was passt. Derselbe Name ersetzt seine Antwort.
- *Nehmen* legt den Termin an und beendet die Runde; danach lässt sich die Zusage teilen. *Rückgängig* löscht den Termin und
  holt die Runde mit den Antworten zurück. *Runde beenden* gibt die Zeiten ohne Termin frei.
- Runden liegen nur auf diesem Gerät und werden nicht abgeglichen.

## Desktop

Dieselben Schritte wie am Handy, als Karte mittig über dem Popover (`desktop/src/lib/ui/EventSheet.svelte`). Wo die
Maus und die Tastatur es bequemer machen, weicht der Desktop ab:

- Öffnen: Klick auf den Termin im Tag, in *Voraus* oder in der Woche; die rechte Maustaste bietet auch *Verschieben*,
  *Bearbeiten* und *Löschen* direkt an. `N` oder das Plus im Kopf legt einen neuen Termin an.
- Zeiten werden getippt („930“, „14:30“) oder mit ↑/↓ und dem Mausrad in Viertelstunden gedreht, Shift: Stunden.
  Der Termin lässt sich auf dem Sonnenbalken mit der Maus ziehen; Mausrad und ←/→ schieben ihn auch dort.
- Der Tag kommt aus dem Monat unter seinem Knopf; die Woche darüber dreht ‹ › oder das Mausrad.
- Das Popover öffnet ein Klick aufs Tray-Symbol oder eine Taste: unter X11 eine eigene aus *Einstellungen*
  (Feld anklicken, Kombination drücken), unter Wayland eine Taste des Desktops mit dem Befehl `daylet --toggle`
  (zeigt oder versteckt es). Ein zweiter Start von Daylet öffnet das Popover der laufenden App.
- Beim Neuanlegen steht das Feld für den Ort gleich da (keine Bildschirmtastatur, die Platz nimmt).
- Tasten: `V` verschieben, `B` bearbeiten, `Entf` löschen, `+` Vorbereitung, Enter (Strg+Enter in der Notiz) sichert,
  Esc geht einen Schritt zurück. Ein geschlossenes Blatt mit Änderungen lässt sich über den Hinweis zurückholen.
- Gelöscht wird sofort; *Rückgängig* (auch Strg+Z, solange der Hinweis steht) schreibt den Termin wieder. Der Hinweis
  bleibt stehen, solange die Maus darauf ist.
- *Route* öffnet den Ort auf OpenStreetMap; steht ein Link im Ort (Videokonferenz), heißt der Knopf *Öffnen*.
- Ortsvorschlag wie am Handy; mehrere passende Orte öffnet *Wählen* als Liste mit ihrer Herkunft. Die früheren Orte
  liest der Desktop beim ersten Blatt aus zwei Jahren des Kontos und behält sie sechs Stunden.

**Planer** (eigenes Fenster: Knopf im Kopf des Popovers, `P`, `daylet --planner`):

- Links drei Monate als Sonnenbalken, in der Mitte 1, 3 oder 7 Tage (`1` `3` `7`) oder die Wochen (`W`), auch mit
  Strg+Mausrad, rechts der gewählte Tag wie im Popover. Wird das Fenster schmal, fällt erst der Tag weg, dann die Monate.
- *Morgen, Nachmittag, Abend, Ganzer Tag, Nur Wochenende* (`F` schaltet durch): passende Tage leuchten, die anderen
  treten zurück. Freie Tage passen auch; eine Tageszeit, die heute vorbei ist, nicht.
- Klick wählt einen Tag, Überfahren in Monaten und Wochen zeigt ein Kärtchen mit *Tag öffnen* und *Termin hier* (mit
  Filter gleich zur passenden Zeit). Die rechte Maustaste bietet dasselbe, in der Zeitachse zur Uhrzeit unter der Maus.
- Ziehen verschiebt einen Termin in Viertelstunden oder auf einen anderen Tag, Esc bricht ab. Ein einzelner Termin ist
  sofort verschoben (*Rückgängig* im Hinweis, der auch Überschneidungen nennt); bei einer Serie oder mit Gästen
  öffnet sich das Blatt mit der neuen Zeit, erst *Sichern* schreibt.
- ←/→ Tag, Bild ↑/↓ Woche, ↑/↓ Termin, Enter öffnet, `V` `B` `Entf` wie im Blatt, `N` neu, `T` heute.

## 12. Offen

- Am Handy mit DAVx⁵ prüfen: ein einzelner Termin und eine Serie, anlegen, verschieben, löschen.

**Später:** auf „frei 12:40–14:30“ in der Wochenliste tippen; „Zahnarzt Di 15 Uhr“ im Titel verstehen; zu- und absagen;
„dieser und alle folgenden“.
