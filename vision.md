# Daylet – Vision

**Less on your mind. More sunshine in your day.**
*Weniger Schatten im Kopf. Mehr Sonne im Alltag.*

Stand: 2026-12-15 · Status: Grundidee festgehalten, Bedienkonzept noch offen (→ [Abschnitt 10](#10-offene-fragen-für-das-bedienkonzept))

---

## 1. Die Idee in einem Satz

Daylet erkennt, welche zukünftigen Ereignisse heute schon Aufmerksamkeit brauchen, hilft bei ihrer
Vorbereitung und schafft dadurch mehr unbelastete Zeit für das Leben im Hier und Jetzt.

Daylet denkt die Kalender-App neu: Nicht *„Wann ist was?“* steht im Mittelpunkt, sondern
**„Was bedeutet das, was in Zukunft passiert, für meinen heutigen Tag?“**

## 2. Das Problem

Vieles, das erst morgen, nächste Woche oder in einem Monat passiert, beschäftigt uns schon heute:

- Ein Geburtstag steht bevor – ein Geschenk muss besorgt werden.
- Morgen ist ein Termin – Unterlagen müssen vorbereitet werden.
- Die Mülltonne muss rausgestellt werden.
- Am Wochenende geht es auf Reisen – der Koffer muss gepackt werden.

Diese Ereignisse **werfen ihre Schatten voraus**. Sie belegen gedanklich Platz und belasten freie Zeit,
lange bevor sie eintreten. Klassische Kalender zeigen das Ereignis, aber nicht seinen Schatten.

## 3. Das Schattenprinzip (Kern und Unterscheidungsmerkmal)

1. Ein zukünftiges Ereignis wird erkannt oder eingetragen.
2. Daylet prüft, ob daraus eine sinnvolle Vorbereitung entsteht.
3. Daylet **schlägt** diese Vorbereitung vor. Der Nutzer entscheidet, ob sie relevant ist.
4. Die angenommene Vorbereitung erscheint als **Schatten** des Ereignisses.
5. Sie wird erledigt und in Daylet abgehakt.
6. Mit jeder erledigten Vorbedingung wird der Schatten kleiner.
7. Sind alle Vorbereitungen erledigt, verschwindet der Schatten.

> **Das Ereignis bleibt bestehen. Nur seine offene Vorbereitung verschwindet.**

### Vorbereitungen werden genannt, nicht verwaltet

Daylet ist keine Aufgabenverwaltung. Eine Vorbereitung ist in Daylet nur **eine Zeile mit einem
Haken**: genannt, sichtbar, als erledigt markierbar. Kein Fortschritt, keine Unteraufgaben, keine
Fristen, kein Tracking. Ist sie abgehakt, schrumpft der Schatten.

Ist eine Vorbereitung größer und braucht mehrere Schritte (eine Reise organisieren, eine Feier
ausrichten), kann sie **an Tasqlet übergeben** werden. Dort wird sie detailliert und Schritt für
Schritt verfolgt. Daylet zeigt weiter nur die eine Zeile und den Schatten.

Aus einer diffusen gedanklichen Last wird eine überschaubare, lösbare Angelegenheit. Es bleibt mehr
**Sonne** – freie, unbelastete Zeit.

### Begriffe (Arbeitsstand)

| Begriff | Bedeutung |
|---|---|
| **Ereignis** | Etwas in der Zukunft: Termin, Geburtstag, Reise, Abholtermin … Quelle meist der Kalender oder das Adressbuch. |
| **Vorbereitung / Vorbedingung** | Was vorher erledigt sein muss, damit das Ereignis keine Last mehr ist. |
| **Schatten** | Die Summe der offenen Vorbereitungen eines Ereignisses, sichtbar bis heute zurückgeworfen. |
| **Sonne / Sunshine** | Zeit, die weder durch Termine noch durch offene Schatten belegt ist. |
| **Typ** | Eine Art von Ereignis mit ihren typischen Vorbereitungen (z. B. „Geburtstag → Geschenk, Glückwunsch“). |

## 4. Daylet lernt Typen – aber bleibt bescheiden

Daylet ist nicht auf eine feste Liste von Ereignisarten beschränkt. **„Lernen“ heißt zuerst: Der
Nutzer bringt Daylet etwas bei**, nicht dass Daylet es automatisch errät.

### Drei Wege zu einem Typ (in dieser Rangfolge)

1. **Aus dem Pool wählen.** Ein Katalog fertiger Typen mit ihren Vorbereitungen („Geburtstag“,
   „Reise“, „Arzttermin“, „Müllabfuhr“ …), aus dem man übernimmt, was passt. Er liegt als JSON im
   gemeinsamen Data-Repository (`bespex/Data`, z. B. `daylet-types/v1/types.json`, mit Schema), ist
   wie die übrigen Datensätze dort ohne App-Release erweiterbar und in der App für den Offline-Betrieb
   mitgeliefert.
2. **Selbst anlegen oder anpassen.** Einen eigenen Typ mit eigenen Vorbereitungen definieren oder
   einen Pool-Typ abwandeln. Das muss **so leichtgewichtig und elegant** sein, dass es Spaß macht:
   eher im Vorbeigehen („Diesen Termin merken als …“, „Das brauche ich jedes Mal: …“) als in einem
   Einstellungsdialog.
3. **Vorschlag aus dem Verhalten** (später, optional). Daylet bemerkt Wiederholungen und bietet an,
   daraus einen Typ zu machen. Auch das bleibt ein Angebot.

### Beispiele



- Geburtstage → Geschenk besorgen, Glückwunsch vorbereiten
- Reisen → Packen, Tickets prüfen, Abwesenheit vorbereiten
- Arzttermine → Unterlagen bereitlegen, Fragen notieren
- Besuche → Wohnung vorbereiten, einkaufen
- Wiederkehrende Alltagssituationen (Müllabfuhr …) → passende Vorbereitung

Ziel sind auch völlig **individuelle Typen**, statt in vorgegebene Kategorien zu zwingen. Der Pool
ist ein Startpunkt, kein Korsett.

**Leitplanke:** Daylet versucht nicht, intelligenter als der Anwender zu sein. Neues bleibt Vorschlag,
bis der Nutzer zustimmt. Lieber ein Vorschlag zu wenig als einer zu viel.

## 5. Die drei Perspektiven (erster Entwurf der Oberfläche)

| Bereich | Leitfrage |
|---|---|
| **TODAY** | Was ist heute wichtig? (Termine heute + Schatten, die heute fällig sind) |
| **AHEAD** | Welche Ereignisse werfen noch Schatten voraus? |
| **SUNSHINE** | Wie viel freie Zeit bleibt mir? |

Ziel: auf einen Blick verstehen, was ansteht, was noch vorbereitet werden muss und wo schon Raum für
Spontanes ist. Ob es drei Ansichten, drei Zonen einer Ansicht oder etwas ganz anderes wird, ist Thema
des Bedienkonzepts.

Dazu kommt ein **elegantes Widget** (Android-Homescreen, auf dem Desktop entsprechend Tray/Popover),
das den Tag und seine Schatten zeigt, ohne dass man die App öffnen muss.

## 6. Design- und Produktphilosophie

Daylet soll:

- einfach und intuitiv sein – übersichtlich nach dem Prinzip von Tasqlet und Maillet,
- im Hintergrund unterstützen, statt Aufmerksamkeit einzufordern,
- nur sinnvolle Vorschläge machen,
- aus Gewohnheiten und Entscheidungen lernen,
- zukünftige Verpflichtungen mit dem heutigen Tag verbinden,
- freie Zeit **sichtbar machen und nicht mit neuen Aufgaben füllen**.

Bewusst **nicht**: überladene Dashboards, unnötige Benachrichtigungen, künstliche
Produktivitätssteigerung, Gamification, eine weitere komplizierte Kalender- oder Aufgabenverwaltung.

**Das Versprechen:** Daylet hilft nicht, jeden Tag noch voller zu planen. Es hilft, das, was heute schon
auf morgen lastet, rechtzeitig aus dem Weg zu räumen.

## 7. Der Produktverbund: Daylet, Maillet, Tasqlet

| App | Im Mittelpunkt | Leitfrage |
|---|---|---|
| **Daylet** | der Tag und seine Schatten | Was bedeutet die Zukunft für heute? |
| **Maillet** | was hereinkommt (E-Mail) | Was steckt in meinen Nachrichten, was muss ich damit tun? |
| **Tasqlet** | was zu tun ist | Was muss ich erledigen, wie behalte ich den Überblick? |

Zusammen ein einfacher Kreislauf:
**Information → Erkenntnis → Vorbereitung → Erledigt → mehr freie Zeit.**

### Grundprinzip: eigenständig, aber verbunden

- **Keine App setzt eine andere voraus.** Daylet ist allein vollständig nutzbar.
- Sind weitere Apps vorhanden, nutzen sie deren Möglichkeiten. **Die Verbindung ist Mehrwert, keine
  Voraussetzung.**
- Ausgetauscht wird nur, was relevant ist; der Nutzer behält die Kontrolle.
- Jede App lernt ihre eigenen Zusammenhänge (Daylet: Vorbereitungen zu Ereignissen; Maillet: relevante
  Absender und Inhalte; Tasqlet: wiederkehrende Aufgaben). Gemeinsam werden sie wertvoller.

### Beispiel: die Geburtstagseinladung

1. **Maillet** empfängt eine Einladung per Mail und erkennt den Geburtstag.
2. **Daylet** zeigt den Geburtstag unter AHEAD und schlägt vor: „Geschenk besorgen“.
3. Der Nutzer nimmt an. Die Vorbereitung steht als Zeile in Daylet.
4. Geschenk besorgt, abgehakt → dieser Teil des Schattens verschwindet.
   (Wäre es eine große Feier statt eines Geschenks, ginge die Vorbereitung an **Tasqlet** und würde
   dort in Schritten geplant.)
5. Der Geburtstag bleibt sichtbar, die gedankliche Verpflichtung ist erledigt.

## 8. Vorhandenes nutzen statt neu erfinden

Daylet baut keine parallele Datenwelt auf, sondern setzt auf die vorhandene Infrastruktur:

| Bestehende Funktion | liefert |
|---|---|
| Kalender | Termine und zukünftige Ereignisse, über **CalDAV** |
| Adressbuch | Personen, Geburtstage, über **CardDAV** |
| E-Mail-Empfang | Nachrichten, Einladungen (über Maillet) |
| Tasqlet (optional) | mehrstufige Vorbereitungen im Detail |

**CalDAV und CardDAV sind die gemeinsame Basis auf beiden Plattformen**, auf Android und auf dem
Desktop gleich. So sehen beide Apps dieselben Termine und Kontakte, und es braucht keinen eigenen
Sync für die Ereignisse selbst.

Was Daylet selbst ergänzt, ist nur die eigene Idee: **Typen, Vorbereitungen (Name + erledigt) und
damit die Schatten.**

## 9. Plattformen und Projektaufbau

- **Android** und **Desktop (Linux)**, angelehnt an Tasqlet/Tasqlet-Android und Maillet/Maillet-Android.
- **Neu gegenüber den Geschwistern:** ein **gemeinsames Verzeichnis** für beide Apps
  (`Daylet/android`, `Daylet/desktop`, gemeinsamer Kern in `Daylet/crates`, wie bei Tasqlet), damit Vision, Konzept und gemeinsame Teile
  (z. B. Datenmodell, Typen, Logik) an einer Stelle liegen.
- Farbe, Tray-Symbol und Themen folgen den gemeinsamen be-spex-Regeln (`../../GESTALTUNG.md`, `../../kit`);
  Daylet braucht eine eigene App-Farbe, klar unterscheidbar von Tasqlet (Rostrot), Maillet (Petrol) und
  CodeDeck. Eine warme Sonnenfarbe läge nahe.

## 10. Offene Fragen für das Bedienkonzept

Für die nächste Session – hier soll das eigentliche Bedienkonzept entstehen.

**Reihenfolge (entschieden 2026-12-15):** zuerst Benutzerführung, Leichtgewichtigkeit und praktische
Anwendbarkeit; erst danach Umsetzbarkeit und Technik (Speicherung, Sync, App-Erkennung, CalDAV-Einrichtung).

**Grundidee schärfen**
- Ist der „Schatten“ eine Metapher in der Sprache oder auch ein sichtbares Gestaltungselement
  (Schattenlänge, Helligkeit, Farbverlauf von Sonne zu Schatten)?
- Was zählt als Ereignis mit Schatten – jeder Termin oder nur solche mit Vorbereitungen?
- Wie weit voraus wirft ein Ereignis seinen Schatten (fester Vorlauf je Typ, gelernt, vom Nutzer gesetzt)?

**Die drei Perspektiven**
- TODAY / AHEAD / SUNSHINE als Tabs, als Zonen einer einzigen Ansicht oder als Zoomstufen?
- Wie wird **SUNSHINE** gemessen und dargestellt: freie Stunden, freie Blöcke, ein Gefühl („sonniger
  Tag“)? Wie ohne Druck, die Zeit zu füllen?
- Wo bleibt der klassische Kalender (Woche/Monat) – braucht Daylet ihn überhaupt, oder verweist es auf
  den System-Kalender?

**Typen anlegen und wählen** (entschieden: Lernen heißt vor allem Konfigurieren, Pool als JSON in `bespex/Data`)
- Wie macht das Anlegen eines Typs Spaß? Aus einem konkreten Termin heraus („So einer ist das …“),
  in einer Typ-Galerie, beides?
- Woran erkennt Daylet, dass ein Termin zu einem Typ gehört: Stichwort im Titel, Kalender, Kontakt,
  Wiederholung, manuelle Zuordnung?
- Was gehört in einen Pool-Eintrag: Name, Symbol, Erkennungsmerkmale, Vorbereitungen mit Vorlauf
  („3 Tage vorher“), Sprachen?
- Pool-Typ übernehmen und abwandeln: Bleibt die Verbindung zum Pool (Updates) oder wird er zur Kopie?
- Wo werden eigene Typen und Haken gespeichert und zwischen Android und Desktop abgeglichen?

**Vorschläge**
- Wie sieht ein Vorschlag aus, und wie nimmt man ihn mit einer Geste an oder lehnt ihn ab?
- Wie erklärt Daylet, *warum* es etwas vorschlägt?

**Widget**
- Was zeigt das Widget minimal (nächster Schatten? Tagesbild Sonne/Schatten?), und was kann man direkt
  darin abhaken?

**Zusammenspiel und Daten**
(entschieden: Kalender und Kontakte über CalDAV/CardDAV; Vorbereitungen leben in Daylet als Name +
Haken, Tasqlet nur für mehrstufige Vorbereitungen)
- Übergabe an Tasqlet: Wie sieht die Geste aus, und wie erfährt Daylet, dass die Aufgabe in Tasqlet
  fertig ist (dann Haken automatisch)?
- Wie entdecken sich die Apps gegenseitig, auf Android und auf dem Desktop?
- Einrichtung von CalDAV/CardDAV so einfach wie in Maillet (Anbieter aus der Adresse erkennen, ggf.
  ein Datensatz in `bespex/Data`)? Welche Kalender zählen für Schatten und Sunshine?
- Benachrichtigungen: grundsätzlich keine? Oder genau eine, rechtzeitig, für einen Schatten, der sonst
  zu spät käme?
