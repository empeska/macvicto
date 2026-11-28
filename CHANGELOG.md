# Changelog

## [0.1.0] - 2026-11-28

### Dodano
- Podstawowy serwer HTTP działający jednowątkowo.
- Obsługę konfiguracji z pliku TOML.
- Integrację z API Forgejo.
- Pobieranie heatmapy aktywności użytkownika Forgejo.
- Endpoint `GET /heatmap` zwracający dane w formacie JSON.
- Podstawowy system logowania zdarzeń i błędów.

### Znane ograniczenia
- Serwer obsługuje jedno żądanie na połączenie.
- Obsługa protokołu HTTP jest podstawowa.
- Funkcjonalności RSS nie są jeszcze zaimplementowane.
