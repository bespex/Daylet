# Termine bearbeiten

Stand: 2026-12-18. Auf dem Handy gebaut und im Emulator geprüft; am Desktop noch nicht.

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
