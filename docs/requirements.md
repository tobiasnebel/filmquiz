# Anforderungen an die Filmquiz-Webanwendung

Stand: 13.12.2026 · Status: Erster Entwurf umgesetzt; weitere Anpassungen in Abstimmung (Abschnitt 9).

Dieses Dokument ordnet die genannten Anforderungen einschließlich der Antworten aus beiden Fragerunden. Die Anforderungen des ersten Entwurfs sind geklärt und umgesetzt. Abschnitt 9 dokumentiert die anschließend gewünschten Änderungen und deren verbleibende Rückfragen; noch offene Vorschläge sind keine beschlossenen Anforderungen.

## 1. Ziel und Begriffe

Die Webanwendung ermöglicht ein moderiertes Filmquiz mit einer an Jeopardy angelehnten Fragetafel: Kategorien bilden zusammen mit Schwierigkeitsstufen die auswählbaren Felder. Anders als bei Jeopardy werden Fragen gestellt.

| Begriff | Bedeutung |
| --- | --- |
| Quizvorlage | Im Adminbereich verwaltetes Quiz mit Titel, Kategorien und Fragen. |
| Quizinstanz | Gestartetes Spiel auf Grundlage einer Quizvorlage mit eigenem Fragenfortschritt und eigenen Team-Punkteständen. |
| Team | Gruppe mit Name und Farbe, die ausschließlich zu einer Quizinstanz gehört. |
| Buzzerseite | Ohne Login erreichbare Seite zum Buzzern für ein bestimmtes Team. |

## 2. Fachliche Anforderungen

### 2.1 Quizvorlagen und Administration

- Ein Admin kann Quizvorlagen anlegen, bearbeiten und löschen.
- Ein Admin kann Quizze starten.
- Eine Quizvorlage hat einen Titel, Kategorien und Fragen.
- Ein Quiz hat mindestens eine und höchstens fünf Kategorien.
- Jede Kategorie hat vier Schwierigkeitsstufen mit den festen Punktwerten 100, 200, 300 und 400.
- Nachträgliche Änderungen an der Quizvorlage verändern bereits gestartete Quizinstanzen nicht.
- Quizinstanzen enthalten eine unabhängige Kopie des Quizinhalts und haben keine Referenz auf die Quizvorlage. Das Löschen einer Vorlage lässt bestehende Instanzen unverändert bestehen.
- Pro Kombination aus Kategorie und Schwierigkeitsstufe gibt es genau eine Frage; die Tafel besteht entsprechend aus vier bis zwanzig Kacheln.
- Unvollständige und fehlerhafte Quizvorlagen dürfen als Entwurf gespeichert werden.
- Der Editor bleibt einfach: Ein JSON-Texteditor genügt.
- Ein Validator prüft die Vorlage. Die angezeigte Rückmeldung lautet ausschließlich „quiz ok“ oder „quiz fehlerhaft“.
- Nur vollständige, gültige Quizvorlagen dürfen gestartet werden. Fehlerhafte Quizvorlagen sind nicht startbar.
- Zur Speicherung genügt eine JSON-Struktur in einer Spalte der PostgreSQL-Datenbank; eine Aufteilung des Quizinhalts in separate relationale Tabellen ist nicht erforderlich.

### 2.2 Fragen und Nachweise

- Fragen werden über die Kombination aus Kategorie und Schwierigkeitsstufe ausgewählt.
- Jede Frage enthält einen Fragetext, einen Antworttext und optional einen Nachweislink, zum Beispiel zu YouTube.
- Eine zusätzliche Musterlösung neben dem Antworttext ist nicht vorgesehen.
- Weitere Medieninhalte wie Bilder, Audio und eingebettete Videos sind nicht vorgesehen. Externe Nachweislinks bleiben möglich.
- Nach „korrekt“ sowie nach „Frage unbeantwortet“ beziehungsweise dem endgültigen Verwerfen werden der Antworttext und ein vorhandener Nachweislink angezeigt.
- Während die Frage noch beantwortet werden kann, wird der Antworttext nicht angezeigt. Das Schließen für eine spätere Auswahl deckt die Antwort nicht auf.

### 2.3 Quizinstanzen und Teams

- Eine Quizinstanz übernimmt den Quizinhalt aus einer Quizvorlage und verwaltet den Spielfortschritt und die Punkte der Teams.
- Vor dem Start werden die Teams für diese Quizinstanz angelegt.
- Pro Quizinstanz sind mindestens ein und höchstens fünf Teams möglich.
- Ein Team hat einen Namen und eine Farbe.
- Mitgliedernamen werden nicht erfasst.
- Teams werden nicht als dauerhaft wiederverwendbare Stammdaten geführt; sie gehören ausschließlich zu ihrer Quizinstanz.
- Jedes Team startet mit null Punkten.
- Teamname und Teamfarbe sind nur vor dem Spielstart änderbar.
- Teamnamen und Farben müssen nicht eindeutig sein; es gibt keine Prüfung auf doppelte Namen oder Farben.
- Nach dem Start sind die Teams fest: Weder Hinzufügen und Entfernen noch Änderungen an Namen und Farben sind möglich. Punktestände ändern sich weiterhin durch Bewertungen.

### 2.4 Aktive Spiele und Lebenszyklus

- Ein aktives Spiel ist dem angemeldeten Nutzer zugeordnet.
- Pro Nutzer darf höchstens ein Spiel gleichzeitig aktiv sein. Der Nutzer kann dieses Spiel fortsetzen oder abbrechen.
- Spielstand, Punktestände und Fragenfortschritt werden so gespeichert, dass das aktive Spiel nach dem Neuladen der Seite fortgesetzt werden kann.
- Verschiedene Nutzer können parallel jeweils ihr eigenes aktives Spiel betreiben. Die Begrenzung auf ein aktives Spiel gilt pro Nutzer, nicht für das gesamte System.
- Abgeschlossene Spiele sind später nicht mehr abrufbar; eine Spielhistorie ist nicht vorgesehen. Die unmittelbare Abschlusszusammenfassung bleibt Teil des Spielablaufs.
- Eine Quizinstanz folgt nicht dem Lebenszyklus ihrer Vorlage. Auch nach dem Löschen der Vorlage kann ein bestehendes aktives Spiel fortgesetzt werden.
- Beim Abbruch eines Spiels werden sämtliche zugehörigen Teamlinks entfernt. Die bisherigen Team-UUIDs besitzen danach keine gültige Zuordnung mehr und erlauben kein Buzzern.

### 2.5 Spielablauf und Punktevergabe

1. Die Hauptansicht zeigt die Fragetafel und eine Leiste mit Teamnamen und Punkteständen.
2. Durch Anklicken von Kategorie und Schwierigkeitsstufe wird eine Frage geöffnet.
3. Beim Öffnen einer Frage ist das erste Buzzern automatisch freigegeben. Eingaben werden nur verarbeitet, wenn eine Frage geöffnet und das Buzzern freigegeben ist.
4. Die erste gültige Buzzereingabe im Backend wird berücksichtigt. Es gibt keine Warteschlange; weitere Eingaben werden bis zur erneuten Freigabe nicht berücksichtigt. Ein Popup zeigt den zugehörigen Teamnamen.
5. Das Popup bietet die Aktionen **korrekt**, **falsch**, **neu buzzern** und **verwerfen**.

| Aktion | Festgelegte Wirkung |
| --- | --- |
| Korrekt | Dem Team wird der Punktwert der Frage gutgeschrieben. Die Frage ist abgeschlossen. Der Antworttext und ein vorhandener Nachweislink werden angezeigt. |
| Falsch | Dem Team wird der Punktwert der Frage abgezogen. Negative Gesamtpunktestände sind erlaubt. Nur der aktuelle Antwortversuch beziehungsweise das Buzzer-Popup wird beendet; die Frage bleibt unerledigt. Weiteres Buzzern erfordert eine ausdrückliche Freigabe der Moderation. |
| Neu buzzern | Die Moderation gibt das Buzzern für die Frage ausdrücklich erneut frei. Alle Teams dürfen wieder buzzern, einschließlich bereits falsch antwortender Teams. |
| Verwerfen / Frage unbeantwortet | Die Frage wird ohne weitere Antwort abgeschlossen, zählt als erledigt und ist nicht erneut auswählbar. Bereits gebuchte Punkte und Abzüge bleiben bestehen. Der Antworttext und ein vorhandener Nachweislink werden angezeigt; anschließend geht es mit der Fragetafel weiter. |
| Für später schließen | Die Moderation schließt eine geöffnete Frage, ohne sie zu finalisieren. Sie bleibt für eine spätere Auswahl verfügbar. |

- Es gibt keine teamspezifische Sperre nach einer falschen Antwort. Die Moderation entscheidet über die weitere Teilnahme und die erneute Freigabe.
- „Falsch“ allein finalisiert eine Frage nicht. Nur „korrekt“ oder „Frage unbeantwortet“ beziehungsweise das endgültige Verwerfen schließen sie endgültig ab.
- Jede durch die Moderation ausgelöste Bewertung addiert beziehungsweise subtrahiert den vollständigen Punktwert. Das gilt auch, wenn dasselbe Team dieselbe Frage mehrfach falsch beantwortet.
- Auch bei einem Fehlbuzzern kann die Moderation erneut zum Buzzern freigeben, ohne zuvor eine Antwort als falsch zu bewerten.
- Wenn niemand antwortet, kann die Moderation die Frage mittels „Frage unbeantwortet“ beenden. Nach Anzeige der Antwort und eines vorhandenen Nachweislinks geht es mit der Fragetafel weiter.
- Eine geöffnete Frage lässt sich auch ohne Buzzereingabe schließen.
- Nach versehentlichem Öffnen entscheidet die Moderation ausdrücklich zwischen endgültigem Verwerfen und dem Schließen zur späteren Wiederverwendung.
- „Verwerfen“ und „Frage unbeantwortet“ bezeichnen hier dieselbe fachliche Wirkung; die genaue Beschriftung der Oberfläche ist noch nicht festgelegt.

### 2.6 Spielende und Auswertung

- Sobald alle Fragen erledigt sind, wird eine Zusammenfassung angezeigt.
- Korrekt beantwortete und verworfene beziehungsweise als unbeantwortet beendete Fragen zählen als erledigt. Für später geschlossene Fragen und ausschließlich falsch beantwortete Fragen zählen nicht als erledigt.
- Die Teams werden absteigend nach ihrem Punktestand aufgelistet.
- Teams mit gleicher Punktzahl erhalten denselben Rang. Eine Stichfrage ist dafür nicht vorgesehen.
- Gewünschte Darstellung: Punktzahl und ergänzende Balken.
- Die Zusammenfassung wird beim Spielabschluss angezeigt. Ein späterer Abruf abgeschlossener Spiele ist nicht vorgesehen.

## 3. Bedienung und Darstellung

### 3.1 Hauptansicht

- Die Fragetafel orientiert sich visuell und in der Auswahl an Jeopardy.
- Teamnamen und Punktestände werden in einer Leiste angezeigt.
- Die Frage öffnet sich durch Auswahl eines Feldes.
- Das Buzzer-Popup zeigt das berücksichtigte Team und die vier vorgesehenen Aktionen.
- Moderation und Publikum nutzen denselben Bildschirm und dieselbe Ansicht.
- Die Oberfläche ist zunächst deutsch.
- Die Oberfläche bietet einen Dark- und einen Light-Modus. Die Auswahl wird lokal gespeichert; ohne gespeicherte Auswahl orientiert sich das UI an der Systemeinstellung.
- Oberflächentexte werden von Anfang an in einer separaten Sprachdatei gepflegt, um spätere Übersetzungen zu vereinfachen. YAML ist das bevorzugte Format.

### 3.2 Mobile Buzzerseite

- Pro Team stellt die Anwendung einen QR-Code bereit, der zur zugehörigen Buzzerseite führt.
- Ein Klick auf ein Team in der Frageübersicht öffnet ein kleines Popup mit dessen QR-Code.
- Es wird jeweils nur der QR-Code eines Teams angezeigt, damit die Teilnehmenden gezielt den passenden Code scannen können.
- Mehrere Personen dürfen für dasselbe Team die Buzzerfunktion nutzen.
- Die Seite dient ausschließlich dem Buzzern und zeigt einen Buzzerbutton.
- Der Button ruft einen zugehörigen Backend-Endpunkt auf.
- Das Buzzern erfolgt durch einen einfachen HTTP-Aufruf. Die UUID in der URL bestimmt das Team; eine zusätzliche Team-ID im Aufruf ist nicht erforderlich.
- Ein Login ist hierfür nicht nötig; eine UUID in der URL genügt als Absicherung.
- Bei einer nicht mehr existierenden oder durch Spielabbruch entfernten Team-UUID zeigt die Buzzerseite ausschließlich an, dass das Team nicht existiert. Sie bietet dann keine nutzbare Buzzerfunktion.

## 4. Benutzer und Zugriffsrechte

- Der Login erfolgt mit Benutzername und Passwort.
- Für den Einstieg ist ein einfacher Adminaccount mit vollständigen Berechtigungen vorgesehen.
- Die Spielverwaltung unterstützt mehrere Nutzeraccounts mit jeweils einem eigenen aktiven Spiel. Zunächst ist ausschließlich die Adminrolle vorgesehen; eine zusätzliche Benutzerrolle ist nicht erforderlich.
- Der Adminaccount wird in einer minimalen Variante in der Datenbank gespeichert.
- Eine Benutzerverwaltung in der Oberfläche ist nicht vorgesehen.
- Ein Loginbildschirm ist vorgesehen.
- Der Admin darf Quizvorlagen verwalten und Quizinstanzen starten und moderieren.
- Teammitglieder benötigen für die Buzzerseite keinen eigenen Benutzeraccount.

## 5. Technik und Architektur

### 5.1 Vorgesehener Technologie-Stack

| Bereich | Vorgabe |
| --- | --- |
| Frontend | Vue |
| Backend | Rust |
| HTTP-Routing und Webserver | Axum |
| Auslieferung statischer Frontend-Dateien | `tower_http::services::ServeDir` |
| Datenbank | PostgreSQL |
| Datenbankzugriff | SeaORM |
| Datenbankmigrationen | `sea-orm-migration` mit explizit eingebundenen SQL-Skripten |
| Zielplattform | Linux genügt |
| Oberflächensprache | Deutsch, Texte in separater Sprachdatei; bevorzugt YAML |

### 5.2 Struktur und Wartbarkeit

- Backend und Frontend liegen gemeinsam in einem Git-Repository, in getrennten Unterverzeichnissen. Build-Konfigurationen, GitHub Actions, Docker-Konfiguration und Dokumentation gehören zum selben Repository.
- Die Anwendung soll möglichst modular aufgebaut sein.
- Das Backend wird mindestens in getrennte Module für Entitäten, API und Datenbankzugriff aufgeteilt.
- Die Definition und Zusammenstellung der Axum-Routen erfolgt ebenfalls in einem separaten Modul; sie wird von den API-Handlern getrennt gehalten.
- Weitere Modulgrenzen werden später bei Bedarf festgelegt.
- Die Struktur soll die Nachvollziehbarkeit und spätere Refactorings erleichtern.
- Als Architekturbeispiel wurde [tobiasnebel/alertservice-rs](https://github.com/tobiasnebel/alertservice-rs) genannt.
- Das Rust-Backend stellt sowohl API-Routen als auch das gebaute Vue-Frontend bereit.
- Die statischen Frontend-Dateien werden mit `tower_http::services::ServeDir` ausgeliefert; das Routing erfolgt mit Axum.
- Der Aufruf vom Handy zum Backend erfolgt über HTTP. Die geöffnete Hauptansicht fragt den Buzzerzustand des eigenen aktiven Spiels per HTTP-Polling im Sekundentakt ab; siehe 5.5.

Hinweis zur Referenz: Das verlinkte Repository konnte bei der Anforderungserfassung nicht über den Webzugriff eingesehen werden. Es wurden daraus keine zusätzlichen Architekturvorgaben abgeleitet.

### 5.3 Build und Betrieb

- Das gesamte Repository kann als Projekt in Visual Studio Code geöffnet und lokal entwickelt werden.
- Backend und Frontend lassen sich als Entwickler jeweils separat per Kommandozeile starten und bauen. Die lokalen Entwicklungs- und Build-Befehle sind unabhängig von Visual Studio Code ausführbar.
- Cargo baut ausschließlich das Rust-Backend.
- Das Vue-Frontend wird separat mit den zugehörigen Frontend-Werkzeugen gebaut.
- Im lokalen Entwicklungsbetrieb laufen Frontend-Entwicklungsserver und Rust-Backend als getrennte Prozesse. Das Frontend kann dabei auf die lokale Backend-API zugreifen.
- Für Frontend und Backend werden GitHub Actions angelegt, mit denen die jeweiligen Builds ausgelöst werden können.
- Der Docker-Build baut Frontend und Backend in getrennten Build-Stages.
- Die Ergebnisse beider Builds werden in einem gemeinsamen Anwendungsimage zusammengeführt.
- Im Betrieb liefert das Rust-Backend das gebaute Frontend mit aus.
- Für die lokale Frontend-Entwicklung muss ein Entwicklungsserver startbar sein, der Änderungen am UI-Code erkennt und die erforderliche Neukompilierung beziehungsweise Aktualisierung übernimmt.
- Ein dockerisierter Start soll in der README beschrieben werden.
- Ein Docker-Compose-Setup startet die Anwendung gemeinsam mit PostgreSQL.
- Das gemeinsame Anwendungsimage lässt sich aus dem Repository mit Docker bauen. Für das Deployment sind keine separat auf dem Zielsystem ausgeführten Cargo- oder Frontend-Builds erforderlich.
- Die Datenbank kann für die lokale Entwicklung auch ohne den Anwendungscontainer über Compose gestartet werden; Backend und Frontend laufen dabei lokal.

### 5.4 Datenbankmigrationen

- Schemaänderungen werden als einfache, versionierte SQL-Skripte gepflegt, beispielsweise `v01-initial-table-structure.sql` und `v02-add-some-metadata-column.sql`.
- Die Migrationsliste und ihre Reihenfolge stehen ausdrücklich im Rust-Code. Eine automatische Suche nach Dateien oder ein implizites Einsammeln der Skripte ist nicht vorgesehen.
- Jedes Skript wird im Code explizit referenziert und aus einer SeaORM-Migration ausgeführt. Eine Einbindung mittels `include_str!` genügt dafür; die SQL-Dateinamen müssen nicht dem Namensschema der Rust-Migrationsmodule entsprechen.
- Die Ausführung wird ausdrücklich aus dem Rust-Code angestoßen. Bereits erfolgreich angewendete Migrationen werden durch die Versionsverwaltung von `sea-orm-migration` erkannt und beim nächsten regulären Migrationslauf nicht erneut ausgeführt.
- Es ist kein eigener Mechanismus zum Auffinden oder Verwalten von Migrationsversionen erforderlich.

Technische Prüfung: SeaORM unterstützt sowohl SQL innerhalb von Migrationen als auch eine explizite, geordnete Migrationsliste und den programmatischen Aufruf des Migrators. Der gewünschte Ansatz ist damit vereinbar; eine Abweichung vom Migrationskonzept ist nicht erforderlich. Quellen: [Migrationen schreiben](https://www.sea-ql.org/SeaORM/docs/migration/writing-migration/), [Migrationen ausführen](https://www.sea-ql.org/SeaORM/docs/migration/running-migration/).

### 5.5 Buzzerkommunikation

- Der Buzzer-Aufruf vom Handy identifiziert über die UUID in der URL ausschließlich das zugehörige Team und damit dessen Spiel.
- Die fachliche Annahme eines Buzzers erfolgt im Backend entsprechend dem aktuellen Fragen- und Freigabezustand. Die erste gültige Eingabe gewinnt; weitere Eingaben bilden keine Warteschlange.
- Die angemeldete Spielansicht fragt im Kontext ihres aktiven Spiels ungefähr einmal pro Sekunde nach dem zuerst berücksichtigten Team und dem Zustand der Buzzerrunde. Der Endpunkt lautet `GET /api/games/{game_id}/buzzer-state`.
- Die Buzzerseiten auf den Handys senden weiterhin nur den Buzzer-Aufruf. Sie müssen für die Übermittlung an die Spielansicht nicht selbst pollen.
- SSE wird für die erste Version nicht eingesetzt.
- Vor einer gültigen Buzzereingabe liefert die Abfrage kein Gewinnerteam. Nach der ersten gültigen Eingabe bleibt das Gewinnerteam für diese Buzzerrunde gespeichert; wiederholtes Lesen verbraucht oder löscht es nicht.
- „Neu buzzern“ beginnt eine neue Buzzerrunde, setzt das bisherige Gewinnerteam zurück und gibt das Buzzern wieder frei. Auch das Öffnen einer Frage beginnt eine neue Buzzerrunde. Antworten aus vorherigen Fragen oder Buzzerrunden dürfen keine Popups mehr auslösen.
- Das Backend bestimmt den Gewinner atomar: Bei nahezu gleichzeitigen Buzzer-Aufrufen darf nur ein Team als erstes Team der aktuellen Buzzerrunde eingetragen werden. Das Polling bestimmt den Gewinner nicht, sondern zeigt das bereits im Backend feststehende Ergebnis an.
- Die Abfrage liefert zusätzlich zum optionalen Team genügend Kontext, um die aktuelle Buzzerrunde und ihren Zustand zu erkennen. Die technische Ausgestaltung kann dafür eine Buzzerrunden-ID und einen Status wie „freigegeben“, „gebuzzert“, „bewertet“ oder „geschlossen“ verwenden.
- Nach einer falschen Bewertung bleibt das Gewinnerteam bis zum Neustart der Buzzerrunde bekannt, aber der Antwortversuch gilt als bewertet. Wiederholte Abfragen und Neuladen dürfen deshalb nicht erneut das Buzzer-Popup für diesen bereits bewerteten Versuch öffnen.
- Das Schließen oder endgültige Abschließen einer Frage beendet die aktuelle Buzzerfreigabe. Ein gespeicherter Gewinner aus dieser Frage darf anschließend kein neues Popup auslösen.
- Polling ist nur für die aktive Spielansicht und bei Bedarf für die geöffnete Frage erforderlich. Nach Spielende, Spielabbruch oder Verlassen der Spielansicht wird es beendet.
- Es laufen keine überlappenden Polling-Anfragen derselben Ansicht. Bei langsamen Antworten wird die nächste Abfrage verzögert. Veraltete Antworten nach einer Moderationsaktion werden ignoriert; die Polling-Antworten dürfen nicht aus einem veralteten HTTP-Cache stammen.
- Im normalen Vordergrundbetrieb kann die Anzeige durch das Polling um bis zu ungefähr ein Abfrageintervall zuzüglich Anfrage- und Verarbeitungszeit verzögert sein. Browserdrosselung oder Verbindungsprobleme können weitere Verzögerungen verursachen. Dies ändert nicht das bereits im Backend bestimmte Gewinnerteam.

Technischer Hintergrund: Langsame Netzwerkabfragen dürfen sich beim periodischen Abfragen nicht überlappen; die Browserdokumentation empfiehlt dafür eine entsprechend gesteuerte Timerfolge. Quelle: [MDN: Hinweise zu setInterval](https://developer.mozilla.org/en-US/docs/Web/API/Window/setInterval#ensure_that_execution_duration_is_shorter_than_interval_frequency).

## 6. Dokumentation

- Die README beschränkt sich vorerst auf den groben Anwendungsinhalt, den lokalen Build und Entwicklerstart sowie den Docker-Build und den dockerisierten Start mit Compose.
- Die technischen Anweisungen beschreiben die nötige Konfiguration und die getrennten Kommandozeilenbefehle für Backend, Frontend und Datenbank, sodass die lokale Entwicklung auch aus Visual Studio Code heraus nachvollziehbar ist.
- Eine fachliche Benutzungsanleitung wird vorerst nicht in die README aufgenommen.
- Die Anforderungen werden in `docs/requirements.md` gepflegt.

## 7. Abgleich der beantworteten Fragen

### 7.1 Zuordnung der ersten Fragerunde

| Ursprüngliche Frage | Ergebnis |
| --- | --- |
| F1 – Belegung der Fragetafel | Geklärt und um JSON-Editor, Validierung und Speicherung erweitert; siehe 2.1. |
| F2 – Inhalt einer Frage | Text, Antworttext und optionaler Link; Antwort und Link erscheinen nach endgültigem Abschluss der Frage; siehe 2.2. |
| F3 – Teamregeln | Ein bis fünf Teams, null Startpunkte, keine Eindeutigkeitsprüfung; nach Start keine Änderungen an den Teams; siehe 2.3. |
| F4 – Ablauf nach korrekt oder falsch | „Korrekt“ finalisiert die Frage; „falsch“ beendet nur den Antwortversuch und zieht Punkte ab. Weiteres Buzzern muss freigegeben werden; siehe 2.5. |
| F5 – Erneutes Buzzern und Verwerfen | Keine Sperre einzelner Teams, jede Bewertung zählt, Abbruch durch Moderation; siehe 2.5. |
| F6 – Konkurrierende Buzzereingaben | Erster Buzzer, keine Warteschlange, erste Freigabe automatisch und weitere Freigaben manuell; siehe 2.5. |
| F7 – Bedienung ohne Buzzereingabe | Verwerfen und Schließen zur späteren Auswahl sind möglich; siehe 2.5. |
| F8 – Spielende und Rangfolge | Verworfene Fragen zählen als erledigt, nur geschlossene nicht. Gleiche Punkte bedeuten gleichen Rang; siehe 2.6. |
| F9 – Laufende Spiele und Speicherung | Durch R2 geklärt: ein aktives Spiel pro Nutzer, Fortsetzen nach Neuladen, Abbrechen, parallele Nutzer, keine abrufbare Historie, Unabhängigkeit von Vorlagen; siehe 2.4. |
| F10 – Moderation, Publikum und Sprache | Gemeinsamer Bildschirm; Deutsch mit separater Sprachdatei, bevorzugt YAML; siehe 3.1. |
| F11 – Zugang zum Buzzer | QR-Code als Popup durch Klick auf ein einzelnes Team; siehe 3.2. |
| F12 – Adminaccounts | Ein Admin in der Datenbank, Loginbildschirm, keine Benutzerverwaltung; siehe 4. |
| F13 – Build und Docker-Start | Getrennte Builds, GitHub Actions, mehrstufiges gemeinsames Docker-Image, Axum und ServeDir, Frontend-Entwicklungsserver und Docker Compose einschließlich PostgreSQL; siehe 5. |

### 7.2 Entscheidungen aus der zweiten Fragerunde

| Restfrage | Entscheidung |
| --- | --- |
| R1 – Fragenzustand nach einer falschen Antwort | „Falsch“ zieht Punkte ab und beendet nur den Antwortversuch. Die Frage bleibt bis „korrekt“ oder „Frage unbeantwortet“ unerledigt. |
| R2 – Laufende Spiele und Speicherung | Pro Nutzer höchstens ein aktives Spiel, fortsetzbar nach Neuladen oder abbrechbar. Verschiedene Nutzer können parallel spielen. Abgeschlossene Spiele sind nicht mehr abrufbar. Instanzen bleiben ohne Referenz auf ihre Vorlage auch nach deren Löschen erhalten. |
| R3 – Anzeige des Antworttexts | Antworttext und vorhandener Nachweislink werden sowohl nach „korrekt“ als auch nach „Frage unbeantwortet“ angezeigt. |
| R4 – Teamanzahl nach Spielstart | Teams sind nach Spielstart fest und nicht editierbar, einschließlich ihrer Anzahl. |
| R5 – Docker Compose | Anwendung und PostgreSQL werden gemeinsam über Docker Compose gestartet. |

Es bestehen keine offenen fachlichen Rückfragen aus den beiden Fragerunden. Die Mindestaufteilung der Backend-Module und das Migrationsverfahren wurden anschließend ebenfalls festgelegt; siehe 5.2 und 5.4.

### 7.3 Technische Abstimmung

#### T1 – Abfrage des Buzzerzustands: geklärt

Die Spielansicht fragt per HTTP-Polling im Sekundentakt nach dem zuerst berücksichtigten Team. Das Backend hält den Gewinner der Buzzerrunde bis zum ausdrücklichen Neustart fest. Für eine korrekte Darstellung nach Bewertungen und bei verspäteten Antworten werden Buzzerrunde und Zustand berücksichtigt; siehe 5.5. Der HTTP-Aufruf vom Handy bleibt unverändert. Damit besteht aus dieser Abstimmung keine offene technische Rückfrage mehr.

## 8. Freigabestatus

Die fachliche und technische Anforderungsklärung ist abgeschlossen. Sämtliche Antworten aus beiden Fragerunden sowie die ergänzenden technischen Vorgaben einschließlich HTTP-Polling und Dark-/Light-Modus wurden übernommen. Die Umsetzung wurde ausdrücklich freigegeben. Ein erster durchgängiger Entwurf ist im gemeinsamen Repository umgesetzt; Build- und Startanweisungen stehen in der README.

## 9. Anpassungen nach dem ersten Praxistest

Die folgenden Änderungen wurden für die nächste Version gewünscht. Die bisherigen Festlegungen zu vier Schwierigkeitsstufen und zur reinen Frage-/Antwortanzeige werden dabei entsprechend erweitert. Noch abzustimmende Details sind unter A1–A4 erfasst. Eine Umsetzung dieser Änderungsrunde ist bislang nicht erfolgt.

### 9.1 Gewünschte Änderungen

| Bereich | Anforderung | Einordnung des Aufwands |
| --- | --- | --- |
| Endgültig unbeantwortet schließen | „Frage unbeantwortet“ erhält ein Warnsymbol und eine dezente Signalfarbe. Vor der endgültigen Aktion erscheint eine Bestätigung ähnlich dem Dialog zum Spielabbruch. Abbrechen der Bestätigung verändert die Frage nicht. | Klein; vorhandener Bestätigungsdialog kann wiederverwendet werden. |
| Antwort direkt von der Tafel ansehen | Ein eigener kleiner Iconbereich der Kachel öffnet ausschließlich Antworttext und vorhandenen Nachweislink. Die Frage wird dabei nicht erneut als Spielaktion geöffnet; Punkte, Buzzer und Abschlussstatus werden nicht verändert. Auf welchen Kacheln das Icon verfügbar ist, wird in A2 geklärt. | Überschaubar; die bisher ausgeblendeten Antworten müssen gezielt über die authentifizierte API abrufbar werden. |
| Antwort auf einem separaten Gerät | Bei der Anzeige „Team … war zuerst“ gibt es ein Moderator-Icon. Es öffnet einen QR-Code sowie darunter einen anklickbaren Link. Dieser öffnet die öffentliche Antwortseite in einem neuen Tab beziehungsweise Fenster. Die Seite benötigt keinen Login und verdeckt die Antwort zunächst; erst ein Klick zeigt sie. Der genaue Geltungsbereich des Links ist in A3 offen. | Mittel; zusätzlicher öffentlicher Zugriff mit eigenem zufälligem Link und definiertem Lebenszyklus. |
| Menü einklappen | Das Menü kann ausgeblendet beziehungsweise eingeklappt werden, insbesondere während eines Spiels. Die Möglichkeit zum erneuten Einblenden bleibt erreichbar. | Klein; Zustand der Darstellung und Anpassung der verfügbaren Spielfläche. |
| Mehr Schwierigkeitsstufen | Eine Quizvorlage unterstützt bis zu sechs Stufen. Mindestanzahl, Punktewerte und einheitliche Anzahl je Kategorie sind in A1 abzustimmen. Bestehende Vorlagen mit vier Stufen bleiben nutzbar. | Mittel; Validierung, Spielzustand und bisher fest auf vier Stufen ausgelegte Darstellung werden angepasst. |
| Teamname am Buzzer | Die Buzzerseite zeigt zusätzlich den Namen des zugehörigen Teams. Ungültige Teamlinks zeigen weiterhin ausschließlich die Meldung, dass das Team nicht existiert. | Klein; Name wird beim Prüfen des Teamlinks mitgeliefert. |
| Ergebnis einer Kachel erkennen | Korrekt beantwortete und endgültig unbeantwortete Fragen haben unterschiedliche Symbole auf der Tafel. | Überschaubar; fachliches Ergebnis muss zusätzlich zum bisherigen Erledigt-Status gespeichert werden. Altdaten benötigen eine neutrale Darstellung; siehe 9.3. |
| Optionales Titelbild | Quizvorlagen können optional ein hochgeladenes Titelbild erhalten. Der genaue Umfang ist in A4 abzustimmen. | Größter Zusatzumfang dieser Runde: Upload, Dateiprüfung, Begrenzung der Größe, Speicherung, Auslieferung sowie Ersetzen und Entfernen. |

### 9.2 Offene Detailentscheidungen

#### A1 – Anzahl und Punkte der Schwierigkeitsstufen

Sollen pro Quiz eine bis sechs oder vier bis sechs Stufen möglich sein? Vorschlag: Alle Kategorien desselben Quiz haben gleich viele Stufen. Die Punktwerte steigen je Stufe um 100, also 100 bis maximal 600. Vierstufige bestehende Vorlagen bleiben unverändert gültig. Mindestanzahl und konkrete Punktewerte sind noch nicht beschlossen.

#### A2 – Verfügbarkeit der Antwortvorschau

Soll das Antwort-Icon nur auf bereits korrekt oder unbeantwortet abgeschlossenen Kacheln verfügbar sein oder zusätzlich auf noch nicht gespielten Fragen? Auf dem gemeinsamen Bildschirm sehen Moderation und Publikum die geöffnete Antwort gleichermaßen. Die Vorschau verändert in beiden Varianten weder Punkte noch den Fragenstatus.

#### A3 – Gültigkeit des öffentlichen Moderator-Antwortlinks

Soll jeder Link fest an eine Frage gebunden sein oder soll ein Link pro Spiel jeweils die aktuelle Frage anzeigen? Ein fester Link pro Frage benötigt keine laufende Synchronisation der Antwortseite, erfordert aber das Scannen eines neuen Codes pro Frage. Ein Spiel-Link kann wiederverwendet werden; beim Fragenwechsel müssen die angezeigte Frage und die verdeckte Antwort jedoch sinnvoll aktualisiert werden.

Vorgeschlagene Begrenzung: Die Links werden spätestens bei Spielende oder Spielabbruch ungültig. Antwortlinks verwenden eigene zufällige UUIDs und werden nicht aus den Team-Buzzerlinks abgeleitet. Diese Details sind noch abzustimmen.

Das Verdecken bis zum Klick schützt vor versehentlichem Mitlesen auf dem Gerät. Wer den öffentlichen Antwortlink besitzt, kann die Antwort aufdecken; ein Login oder ein Identitätsnachweis der Moderation ist ausdrücklich nicht vorgesehen.

#### A4 – Umfang des Titelbild-Uploads

Vorgeschlagener kleiner Umfang: ein Titelbild pro Quizvorlage, JPEG/PNG/WebP bis 5 MB, im Vorlageneditor hochladen, ersetzen und entfernen, Anzeige in der Quizbibliothek. Keine Bildbearbeitung, kein Zuschneiden und keine Medienbibliothek.

Vorgeschlagene Speicherung: Bilddaten in PostgreSQL, damit bestehendes Compose-Deployment und Datenbanksicherung auch die Bilder umfassen und kein zusätzlicher Datei-Speicherort benötigt wird. Die Bilddaten vergrößern entsprechend die Datenbank und deren Sicherungen. Bei Speicherung im Dateisystem wären dagegen ein zusätzliches persistentes Volume sowie dessen Sicherung erforderlich.

Der Umfang, die Formate, das Größenlimit und die Art der Speicherung sind noch nicht beschlossen. Als einfachere Alternative kann zunächst eine externe Bild-URL unterstützt oder die Funktion zurückgestellt werden.

### 9.3 Bestehende laufende Spiele

- Laufende Spiele dürfen durch diese Anpassungen weder zurückgesetzt werden noch Punktestände verlieren.
- Der erste Entwurf speichert pro Kachel nur einen booleschen Erledigt-Status. Bei früher abgeschlossenen Fragen lässt sich daraus nicht rekonstruieren, ob sie korrekt beantwortet oder als unbeantwortet beendet wurden.
- Vorschlag für die Umstellung: Bereits erledigte Kacheln ohne genaues Ergebnis behalten ein neutrales Erledigt-Symbol. Neue Bewertungen speichern das Ergebnis ausdrücklich und erhalten das passende Symbol. Dieser Vorschlag erfordert keinen Neustart bestehender Spiele.
- Neue Felder und gegebenenfalls zusätzliche Tabellen werden durch nachvollziehbare Zustandsanpassungen und explizit registrierte SQL-Migrationen ergänzt. Bestehende vierstufige Spielinstanzen behalten ihre ursprüngliche Fragenzahl.

### 9.4 Status der Änderungsrunde

Die gewünschten Änderungen sind erfasst. A1–A4 werden vor der vollständigen Umsetzung geklärt; ihre Vorschläge wurden noch nicht als Entscheidungen übernommen. Das bedingte Go des Nutzers gilt, sobald die offenen Details geklärt sind. Eine erneute rein formale Freigabe ist danach nicht erforderlich.
