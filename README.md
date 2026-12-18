# Filmquiz

Eine moderierte Filmquiz-Webanwendung mit Jeopardy-Fragetafel, temporären Teams, QR-Handybuzzern und Dark-/Light-Modus. Vue und TypeScript bilden die Oberfläche; Rust, Axum und SeaORM das Backend. Die Daten liegen in PostgreSQL.

## Voraussetzungen

- Rust ab 1.85 und Cargo
- Node.js 22 ab 22.12 und npm
- Docker mit Docker Compose

Frontend, Backend und Konfiguration liegen gemeinsam in diesem Repository:

```text
backend/       Rust: entities, api, database, domain, routes, migrations
frontend/      Vue, Vite, deutsche YAML-Sprachdatei
docs/          Anforderungen
compose.yaml   Anwendung und PostgreSQL
Dockerfile     Getrennte Build-Stages, gemeinsames Anwendungsimage
```

## Konfiguration

Im Repository-Stamm `.env.example` nach `.env` kopieren. `POSTGRES_PASSWORD`, die entsprechende Zugangsdatenkomponente in `DATABASE_URL` und `ADMIN_PASSWORD` setzen. Das Adminpasswort benötigt mindestens acht Zeichen. Für das Datenbankpasswort empfiehlt sich eine lange alphanumerische Zeichenfolge, die direkt in der Verbindungs-URL verwendet werden kann.

Beim ersten Start werden das Datenbankschema, der Adminaccount und ein Beispielquiz angelegt. Passwörter werden mit Argon2 gehasht. `ADMIN_USERNAME` und `ADMIN_PASSWORD` werden nur zur erstmaligen Accountanlage verwendet; spätere Änderungen an diesen Umgebungsvariablen überschreiben keinen bestehenden Account.

`.env` und lokale Build-Ergebnisse werden nicht versioniert. Bei HTTPS-Betrieb `COOKIE_SECURE=true` setzen. Der Server lauscht standardmäßig auf Port 3000.

## Lokale Entwicklung

Das gesamte Repository kann als Ordner in VS Code geöffnet werden. Optionale VS-Code-Tasks für Datenbank, Backend und Frontend sind vorhanden. Alle Befehle funktionieren auch in normalen Terminals.

Im Repository-Stamm die Datenbank starten:

```sh
docker compose up -d db
```

Backend in einem eigenen Terminal:

```sh
cd backend
cargo run
```

Das Backend liest die `.env` im Repository-Stamm. Die explizit registrierten SQL-Migrationen werden beim Start über SeaORM ausgeführt; bereits angewendete Versionen werden übersprungen.

Frontend in einem zweiten Terminal:

```sh
cd frontend
npm ci
npm run dev
```

Die Entwicklungsoberfläche ist unter <http://localhost:5173> erreichbar. Vite aktualisiert UI-Änderungen und leitet `/api` an das lokale Backend auf Port 3000 weiter. Rust-Änderungen erfordern einen Neustart des Backends.

Für die Handyverbindung die Oberfläche über die im Netzwerk erreichbare Adresse des Rechners öffnen, beispielsweise `http://192.168.1.10:5173`. QR-Links verwenden die Adresse, unter der die Oberfläche geöffnet wurde. Die betreffenden Ports müssen im lokalen Netzwerk erreichbar sein.

Falls die lokale Docker-Konfiguration eine nicht erreichbare `DOCKER_HOST`-Adresse vorgibt, kann Docker Desktop explizit gewählt werden: `docker --context desktop-linux compose up -d db`.

## Builds und Prüfungen

Backend:

```sh
cd backend
cargo build --locked
cargo test --locked
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
```

Der PostgreSQL-Integrationstest verwendet eine eigene temporäre Datenbankschema-Struktur und wird nur ausgeführt, wenn `TEST_DATABASE_URL` gesetzt ist. Die dort angegebene Datenbank muss Schemaanlage erlauben. Die Entwicklungsdaten werden nicht als Testdaten verwendet.

Frontend:

```sh
cd frontend
npm ci
npm run build
```

Für Browser-Prüfungen ohne Datenbankänderungen das Frontend starten und im Frontend-Verzeichnis `npm run test:e2e -- ui-safe.spec.ts history-hints.spec.ts active-game.spec.ts manual-team.spec.ts` ausführen. Diese Tests fangen die API-Aufrufe ab und prüfen unter anderem Formular/JSON-Abgleich, Hinweislinks, Spielhistorie, Bestätigungen, Kachelvorschau, Menü und öffentliche Seiten.

Die vollständigen Spieltests in `game.spec.ts` werden gegen eine dafür vorgesehene Testinstanz mit Backend und Frontend ausgeführt; sie legen Testquizze und Spiele an. `E2E_USERNAME` und `E2E_PASSWORD` können Testzugangsdaten vorgeben, sonst werden die lokalen Zugangsdaten aus `.env` gelesen. Unter Windows wird das vorhandene Microsoft Edge verwendet; auf anderen Plattformen zunächst `npx playwright install chromium` ausführen. Optional kann `PLAYWRIGHT_CHANNEL` einen anderen installierten Browser wählen. `E2E_BASE_URL` überschreibt die Standardadresse `http://localhost:5173`.

Die GitHub-Actions-Workflows `Backend` und `Frontend` prüfen und bauen die jeweiligen Teile bei passenden Änderungen und können auch manuell ausgelöst werden. Der Backend-Workflow führt den Integrationstest mit einer PostgreSQL-Testdatenbank aus.

## Docker-Build und Start

Im Repository-Stamm:

```sh
docker compose up --build -d
```

Die Anwendung ist anschließend unter <http://localhost:3000> erreichbar. Compose startet PostgreSQL mit persistentem Volume und die Anwendung. Rust liefert API und gebautes Frontend aus. Auf dem Zielsystem werden für diesen Build nur Docker und Compose benötigt.

Das gemeinsame Image kann auch separat gebaut werden:

```sh
docker build -t filmquiz:local .
```

Für GHCR:
```sh
docker build -t filmquiz:local --label org.opencontainers.image.source="https://github.com/[your_gh_user]/filmquiz" .

docker login ghcr.io -u [your_gh_user]
docker tag filmquiz:local ghcr.io/[your_gh_user]/filmquiz:latest
docker push ghcr.io/[your_gh_user]/filmquiz:latest
```

Der Workflow `Docker image` baut beim Veröffentlichen eines GitHub-Releases das gemeinsame Image für `linux/amd64` und veröffentlicht es unter `ghcr.io/tobiasnebel/filmquiz`. Er setzt `latest` und den vollständigen Git-Tag des Releases (beispielsweise `v1.2.3`); auch Vorabversionen aktualisieren `latest`. Der Build läuft auf dem GitHub-Runner und verwendet einen BuildKit-Cache. Die Anmeldung erfolgt über den automatisch bereitgestellten `GITHUB_TOKEN`, zusätzliche Secrets sind nicht erforderlich.

Unter **Actions → Docker image → Run workflow** kann der Build auch manuell gestartet werden. Das optionale Feld `tag` wählt einen vorhandenen Git-Tag zum Bauen und Veröffentlichen aus. Ohne Eingabe wird der ausgewählte Branch oder Tag gebaut; Branch-Builds veröffentlichen nur `latest`. Der Workflow muss für manuelle Starts auf dem Default-Branch vorhanden sein.

Für die Bereitstellung auf dem Server beim Dienst `quiz` in `compose.yaml` die Zeile `build: .` entfernen und `image: ghcr.io/tobiasnebel/filmquiz:latest` setzen. Danach:

```sh
docker compose pull quiz
docker compose up -d --no-build quiz
```

Bei einem privaten GHCR-Paket zuvor auf dem Server mit `docker login ghcr.io -u tobiasnebel` anmelden und als Passwort einen Personal Access Token (classic) mit `read:packages` verwenden. Ein öffentliches Paket kann ohne Anmeldung geladen werden.

Status, Logs und Beenden:

```sh
docker compose ps
docker compose logs -f quiz
docker compose down
```

`docker compose down` erhält das Datenbankvolume. Die lokale Entwicklung und der Compose-Anwendungscontainer verwenden standardmäßig beide Port 3000; vor dem Wechsel den jeweils anderen Backendprozess stoppen.
