// Translates common technical backend/system errors into clear German messages.

export function friendlyError(error: unknown): string {
  const raw = error instanceof Error ? error.message : String(error);
  const lower = raw.toLowerCase();

  if (lower.includes("keyring") || lower.includes("secret service") || lower.includes("collection is locked")) {
    return "Der Schlüsselbund des Systems ist gesperrt oder nicht verfügbar. Bitte entsperren und erneut versuchen.";
  }
  if (lower.includes("unauthorized") || lower.includes("401") || lower.includes("authentication")) {
    return "Anmeldung fehlgeschlagen. Prüfe Zugangsdaten unter Verbindungen.";
  }
  if (lower.includes("timed out") || lower.includes("timeout")) {
    return "Der Server antwortet nicht rechtzeitig. Versuch es gleich noch einmal.";
  }
  if (
    lower.includes("connection refused") ||
    lower.includes("network") ||
    lower.includes("dns") ||
    lower.includes("failed to lookup")
  ) {
    return "Keine Netzverbindung zum Server. Prüfe deine Internetverbindung.";
  }
  if (lower.includes("permission denied")) {
    return "Zugriff verweigert. Prüfe die Rechte für Datei oder Ordner.";
  }
  if (lower.includes("no data folder")) {
    return "Der Datenordner konnte nicht bestimmt werden.";
  }
  if (lower.includes("clipboard")) {
    return "Zugriff auf die Zwischenablage fehlgeschlagen.";
  }
  return raw;
}
