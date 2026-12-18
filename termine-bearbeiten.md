# Termine bearbeiten

Stand: 2026-12-18. Auf dem Handy gebaut und im Emulator geprüft; am Desktop noch nicht.

Grundsatz und Blatt beschreiben den heutigen Stand der App. Geplant ist, sie durch [benutzerfuehrung.md](benutzerfuehrung.md)
abzulösen; die Regeln für Zeiten und Serien gelten weiter.

## Grundsatz

Wer einen Termin antippt, will meist eines von dreien: nachsehen, verschieben oder die Uhrzeit ändern. Genau das
liegt offen. Alles Weitere steckt unter *Mehr*. Es gibt keinen Wechsel zwischen Ansehen und Bearbeiten: Was da
steht, lässt sich dort ändern, wo es steht.

## Das Blatt

Ein Tipp auf den Termin im Tag öffnet ein Blatt von unten.

- **Offen:** Titel, Kalender, Tag mit ‹ › für einen Tag früher oder später, Beginn und Ende mit der Dauer, der Ort,
  wenn es einen gibt.
- **Unter *Mehr*:** Ort, Erinnerung, ganztägig, letzter Tag, Notiz, löschen.
- ***Sichern*** erscheint erst, wenn sich etwas geändert hat. Bis dahin ist nichts geschrieben.
- **Rückgängig:** nach dem Sichern 8 Sekunden lang. Wer das Blatt mit Änderungen wegwischt, holt sie genauso zurück.
- **Löschen** fragt an Ort und Stelle einmal nach und lässt sich nicht zurücknehmen.

## Regeln

Die Zeiten rechnet der Kern (`daylet_core::edit`):

- Neuer Tag oder neuer Beginn: Die Dauer bleibt. Nur ein neues Ende ändert sie.
- Ein Ende vor dem Beginn meint den nächsten Tag.
- Ganztägig und zurück bringt die Uhrzeiten wieder.

Vorbereitungen und ein ausgeblendeter Vorschlag ziehen mit dem Termin um, auch beim Rückgängigmachen. Wird eine ganze
Serie geändert, bleibt ihr Tag und damit auch jede Vorbereitung.

## Serien

- Vorgabe ist *Nur diesen sichern*, daneben *Ganze Serie*.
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
braucht die Wiederholungsregel noch einmal, sonst bleibt nur der erste Termin in der Liste.
