# Termine bearbeiten

Stand: 2026-12-19. Auf dem Handy gebaut und im Emulator geprüft; am Desktop das Schreiben über CalDAV gebaut und gegen Radicale geprüft.

Hier stehen die Regeln für Zeiten und Serien und die Eigenheiten von Androids Kalender. Wie man einen Termin ansieht,
verschiebt, bearbeitet, anlegt und löscht, steht in [benutzerfuehrung.md](benutzerfuehrung.md).

## Regeln

Die Zeiten rechnet der Kern (`daylet_core::edit`):

- Neuer Tag oder neuer Beginn: Die Dauer bleibt. Nur ein neues Ende ändert sie.
- Ein Ende vor dem Beginn meint den nächsten Tag.
- Ganztägig und zurück bringt die Uhrzeiten wieder.

Vorbereitungen und ein ausgeblendeter Vorschlag ziehen mit dem Termin um, auch beim Rückgängigmachen. Wird eine ganze
Serie geändert, bleibt ihr Tag und damit auch jede Vorbereitung.

## Serien

- Gefragt wird beim Sichern und Löschen, und nur, wenn beides geht. Vorgabe beim Ändern ist der eine Termin.
- Für die ganze Serie geht eine neue Uhrzeit am selben Tag, aber kein anderer Wochentag. Hat die Serie ein Enddatum oder
  schon abweichende Termine, lässt sich ihre Uhrzeit nur je Termin ändern: Diese hängen an der alten Zeit.
- „Dieser und alle folgenden“ gibt es nicht.
- Serien, die mit keinem Konto abgeglichen sind, ändert Daylet nur als Ganzes. Androids Kalender verliert dort sonst
  die übrigen Termine aus der Liste (im Emulator mit API 36 nachgestellt, auch ohne Daylet).

## Was sich nicht ändern lässt

- Geburtstage (sie kommen aus den Kontakten) und Termine in schreibgeschützten Kalendern.
- Einladungen von anderen: nur die eigene Erinnerung. Zu- und absagen kann Daylet noch nicht.

## Technik

`EventStore.kt` liest und schreibt über Androids Kalender (`WRITE_CALENDAR`), DAVx⁵ trägt die Änderung zum Server.
Zwei Eigenheiten des Anbieters: Eine Ausnahme einer Serie nimmt eine Dauer, kein Ende; eine neue Zeit für die Serie
braucht die Wiederholungsregel noch einmal, sonst bleibt nur der erste Termin in der Liste. Neue Termine bekommen ihre UID von
Daylet, damit die Vorbereitungen sie auf jedem Gerät finden.

### Desktop: über CalDAV

Der Desktop ändert das Kalenderobjekt auf dem Server (`daylet_view::ics`, gesendet von `desktop/src-tauri/src/events.rs`):

- Geschrieben wird nur, wenn das Objekt noch so ist, wie es gelesen wurde (`If-Match` mit dem ETag). Sonst liest
  Daylet das Konto neu und überschreibt nichts.
- Ein einzelner Termin einer Serie wird zur Ausnahme (`RECURRENCE-ID`), Löschen nimmt ihn mit `EXDATE` aus der Serie.
  Eine Ausnahme behält die `SEQUENCE` der Serie: `calcard` ordnet sie sonst nicht zu. Ausnahmen anderer Programme
  mit eigener `SEQUENCE` gleicht Daylet beim Lesen an.
- Zeiten werden in der Form geschrieben, die der Termin hatte (seine Zeitzone, UTC oder ohne Zone). Neue Termine
  stehen in UTC, neue Serien ohne Zone, damit sie über die Sommerzeit bei ihrer Stunde bleiben; so nennt Daylet keine
  Zeitzone, die das Objekt nicht beschreibt.
- Alles, was Daylet nicht kennt (Gäste, Farben, Felder anderer Programme), bleibt im Objekt stehen.
- *Rückgängig* schreibt das Objekt, wie es vorher war, zurück; ein gelöschtes neu. Deshalb löscht der Desktop sofort
  und nicht erst nach Ablauf des Hinweises wie das Handy.

