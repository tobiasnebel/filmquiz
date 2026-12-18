# Anforderungen an die Filmquiz-Webanwendung

Stand: 15.12.2026 · Status: Spielhistorie und optionale Hinweislinks umgesetzt.

Dieses Dokument ordnet die genannten Anforderungen einschließlich der Antworten aus beiden Fragerunden und der anschließenden Anpassungen. Abschnitt 9 beschreibt die umgesetzten Entscheidungen nach dem ersten Praxistest und den Formular-Editor. Abschnitt 10 enthält die umgesetzte Änderungsrunde zu Spielhistorie und Hinweislinks, die Zurückstellung der Benutzerrollen und die Vorgaben zum Umgang mit lokalen Entwicklungsdaten. Dazu bestehen keine offenen fachlichen Rückfragen.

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
- Ein Quiz hat eine bis sechs Schwierigkeitsstufen. Alle Kategorien desselben Quiz haben gleich viele Stufen. Die festen Punktwerte sind der Reihe nach 100, 200, 300, 400, 500 und 600, soweit die jeweilige Stufe vorhanden ist.
- Nachträgliche Änderungen an der Quizvorlage verändern bereits gestartete Quizinstanzen nicht.
- Quizinstanzen enthalten eine unabhängige Kopie des Quizinhalts und haben keine Referenz auf die Quizvorlage. Das Löschen einer Vorlage lässt bestehende Instanzen unverändert bestehen.
- Pro Kombination aus Kategorie und Schwierigkeitsstufe gibt es genau eine Frage; die Tafel besteht entsprechend aus einer bis dreißig Kacheln.
- Unvollständige und fehlerhafte Quizvorlagen dürfen als Entwurf gespeichert werden.
- Ein einfacher Formular-Editor bietet Felder für Quiztitel, Kategorien, Schwierigkeitsstufen, Fragetext, Antworttext sowie optionale Nachweis- und Hinweislinks und erzeugt daraus den JSON-Payload.
- Der JSON-Texteditor bleibt als zweite Ansicht erhalten. Beide Ansichten bearbeiten denselben Entwurf.
- Kategorien und Stufen werden im Formular innerhalb der gültigen Grenzen ergänzt; das Entfernen gefüllter Kategorien oder Stufen erfordert eine Bestätigung.
- Fehlerhaftes oder im Formular nicht verlustfrei darstellbares JSON bleibt im Quelltext erhalten. Das Formular wird erst verfügbar, wenn die Struktur darstellbar ist. Überzählige Kategorien und Stufen können zur manuellen Korrektur im Formular angezeigt werden; sie werden nicht automatisch gelöscht.
- Ein Validator prüft die Vorlage. Die angezeigte Rückmeldung lautet ausschließlich „quiz ok“ oder „quiz fehlerhaft“.
- Nur vollständige, gültige Quizvorlagen dürfen gestartet werden. Fehlerhafte Quizvorlagen sind nicht startbar.
- Zur Speicherung genügt eine JSON-Struktur in einer Spalte der PostgreSQL-Datenbank; eine Aufteilung des Quizinhalts in separate relationale Tabellen ist nicht erforderlich.

### 2.2 Fragen und Nachweise

- Fragen werden über die Kombination aus Kategorie und Schwierigkeitsstufe ausgewählt.
- Jede Frage enthält einen Fragetext, einen Antworttext, optional einen Nachweislink und optional einen Hinweislink, zum Beispiel zu YouTube.
- Der Hinweislink wird unter der geöffneten Frage angezeigt, auch vor der Auflösung, und öffnet sein Ziel in einem neuen Tab beziehungsweise Fenster. Er ist unabhängig vom erst bei der Auflösung angezeigten Nachweislink.
- Eine zusätzliche Musterlösung neben dem Antworttext ist nicht vorgesehen.
- Weitere Medieninhalte wie Bilder, Audio und eingebettete Videos sind nicht vorgesehen. Externe Nachweislinks bleiben möglich.
- Nach „korrekt“ sowie nach „Frage unbeantwortet“ beziehungsweise dem endgültigen Verwerfen werden der Antworttext und ein vorhandener Nachweislink angezeigt.
- Während die Frage noch beantwortet werden kann, wird der Antworttext nicht angezeigt. Das Schließen für eine spätere Auswahl deckt die Antwort nicht auf.
- Auf bereits deaktivierten Kacheln öffnet ein separates Antwort-Icon eine reine Antwortansicht mit Nachweislink. Diese Vorschau verändert weder Punkte noch Fragenstatus oder Buzzerzustand. Auf noch nicht gespielten Kacheln gibt es kein Antwort-Icon.
- Ein öffentlicher, zufälliger Moderator-Link pro laufendem Spiel führt zu einem Cheatsheet mit allen Fragen, Antworten, Punktwerten und vorhandenen Nachweislinks. Ein einmaliger Klick deckt die gesamte Liste auf. Der Link wird bei Spielende oder Abbruch ungültig und ist unabhängig von den Team-Buzzerlinks.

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
- Solange ein aktives Spiel bekannt ist und die Anzeige „Spiel fortsetzen“ erscheint, sind sämtliche „Spiel vorbereiten“-Buttons deaktiviert. Nach Spielende oder Abbruch werden sie wieder freigegeben, soweit die Vorlage gültig ist. Vor einer neuen Vorbereitung wird zusätzlich der Serverzustand geprüft, um Änderungen in anderen Tabs zu berücksichtigen.
- Fortsetzen und Öffnen des Abbruchdialogs gleichen die aktive Instanz mit dem Server ab. Wurde sie inzwischen beendet oder ersetzt, wird die Übersicht aktualisiert. Ein fehlgeschlagener Abbruch einer veralteten Instanz darf nicht automatisch ein anderes, noch nicht bestätigtes Spiel abbrechen.
- Spielstand, Punktestände und Fragenfortschritt werden so gespeichert, dass das aktive Spiel nach dem Neuladen der Seite fortgesetzt werden kann.
- Verschiedene Nutzer können parallel jeweils ihr eigenes aktives Spiel betreiben. Die Begrenzung auf ein aktives Spiel gilt pro Nutzer, nicht für das gesamte System.
- Abgeschlossene Ergebnisse werden in einer Spielhistorie beim zugehörigen Benutzeraccount gespeichert; jeder Nutzer kann ausschließlich die eigenen Ergebnisse abrufen. Vollständige Spielinstanzen werden nicht archiviert. Die unmittelbare Abschlusszusammenfassung bleibt Teil des Spielablaufs; siehe Abschnitt 10.1.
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
- Solange eine geöffnete Frage auf eine erste Buzzereingabe wartet, werden Buttons für alle Teams angezeigt. Die Moderation kann damit ein Team direkt auswählen und anschließend wie gewohnt korrekt oder falsch bewerten. Die Auswahl vergibt selbst keine Punkte und unterliegt derselben Buzzerrunde wie Handy-Buzzer; eine bereits angenommene Eingabe wird nicht überschrieben.
- Nach einer falschen Antwort muss auch für die direkte Teamauswahl zuerst „Neu buzzern“ freigegeben werden.
- „Für später schließen“ hat einen dezenten, dauerhaft sichtbaren Rahmen, damit die Aktion auch ohne Mouse-over als Button erkennbar ist.
- „Falsch“ allein finalisiert eine Frage nicht. Nur „korrekt“ oder „Frage unbeantwortet“ beziehungsweise das endgültige Verwerfen schließen sie endgültig ab.
- Jede durch die Moderation ausgelöste Bewertung addiert beziehungsweise subtrahiert den vollständigen Punktwert. Das gilt auch, wenn dasselbe Team dieselbe Frage mehrfach falsch beantwortet.
- Auch bei einem Fehlbuzzern kann die Moderation erneut zum Buzzern freigeben, ohne zuvor eine Antwort als falsch zu bewerten.
- Wenn niemand antwortet, kann die Moderation die Frage mittels „Frage unbeantwortet“ beenden. Nach Anzeige der Antwort und eines vorhandenen Nachweislinks geht es mit der Fragetafel weiter.
- Eine geöffnete Frage lässt sich auch ohne Buzzereingabe schließen.
- Nach versehentlichem Öffnen entscheidet die Moderation ausdrücklich zwischen endgültigem Verwerfen und dem Schließen zur späteren Wiederverwendung.
- „Verwerfen“ und „Frage unbeantwortet“ bezeichnen hier dieselbe fachliche Wirkung; die genaue Beschriftung der Oberfläche ist noch nicht festgelegt.
- „Frage unbeantwortet“ trägt ein Warnsymbol und eine dezente Signalfarbe. Die endgültige Aktion erfordert eine ausdrückliche Bestätigung; Abbrechen des Dialogs verändert nichts.
- Neue Abschlüsse speichern getrennt, ob eine Frage korrekt beantwortet oder unbeantwortet abgeschlossen wurde. Beide Fälle haben unterschiedliche Symbole auf der Tafel. Altdaten ohne genaues Ergebnis behalten ein neutrales Symbol.

### 2.6 Spielende und Auswertung

- Sobald alle Fragen erledigt sind, wird eine Zusammenfassung angezeigt.
- Korrekt beantwortete und verworfene beziehungsweise als unbeantwortet beendete Fragen zählen als erledigt. Für später geschlossene Fragen und ausschließlich falsch beantwortete Fragen zählen nicht als erledigt.
- Die Teams werden absteigend nach ihrem Punktestand aufgelistet.
- Teams mit gleicher Punktzahl erhalten denselben Rang. Eine Stichfrage ist dafür nicht vorgesehen.
- Gewünschte Darstellung: Punktzahl und ergänzende Balken.
- Die Zusammenfassung wird beim Spielabschluss angezeigt. Zusätzlich sind abgeschlossene Ergebnisse später als Spielhistorie abrufbar; Umfang und die Beschränkung auf eigene Ergebnisse stehen in Abschnitt 10.1.

## 3. Bedienung und Darstellung

### 3.1 Hauptansicht

- Die Fragetafel orientiert sich visuell und in der Auswahl an Jeopardy.
- Teamnamen und Punktestände werden in einer Leiste angezeigt.
- Die Frage öffnet sich durch Auswahl eines Feldes.
- Das Buzzer-Popup zeigt das berücksichtigte Team und die vier vorgesehenen Aktionen.
- Moderation und Publikum nutzen denselben Bildschirm und dieselbe Ansicht.
- Das Menü lässt sich vollständig einklappen. Eine weiterhin erreichbare Schaltfläche blendet es wieder ein; die Auswahl wird lokal gespeichert und die Spielfläche nutzt den frei werdenden Platz.
- Der Moderator-Link ist sowohl auf der Fragetafel als auch über ein Icon bei „Team … war zuerst“ zugänglich. Ein Popup zeigt einen QR-Code und darunter einen anklickbaren Link zum Öffnen des spielweiten Cheatsheets in einem neuen Tab beziehungsweise Fenster.
- Die Oberfläche ist zunächst deutsch.
- Die Oberfläche bietet einen Dark- und einen Light-Modus. Die Auswahl wird lokal gespeichert; ohne gespeicherte Auswahl orientiert sich das UI an der Systemeinstellung.
- Oberflächentexte werden von Anfang an in einer separaten Sprachdatei gepflegt, um spätere Übersetzungen zu vereinfachen. YAML ist das bevorzugte Format.

### 3.2 Mobile Buzzerseite

- Pro Team stellt die Anwendung einen QR-Code bereit, der zur zugehörigen Buzzerseite führt.
- Ein Klick auf ein Team in der Frageübersicht öffnet ein kleines Popup mit dessen QR-Code.
- Es wird jeweils nur der QR-Code eines Teams angezeigt, damit die Teilnehmenden gezielt den passenden Code scannen können.
- Mehrere Personen dürfen für dasselbe Team die Buzzerfunktion nutzen.
- Die Seite dient dem Buzzern und zeigt den zugehörigen Teamnamen sowie einen Buzzerbutton.
- Der Button ruft einen zugehörigen Backend-Endpunkt auf.
- Das Buzzern erfolgt durch einen einfachen HTTP-Aufruf. Die UUID in der URL bestimmt das Team; eine zusätzliche Team-ID im Aufruf ist nicht erforderlich.
- Ein Login ist hierfür nicht nötig; eine UUID in der URL genügt als Absicherung.
- Bei einer nicht mehr existierenden oder durch Spielabbruch entfernten Team-UUID zeigt die Buzzerseite ausschließlich an, dass das Team nicht existiert. Sie bietet dann keine nutzbare Buzzerfunktion.

## 4. Benutzer und Zugriffsrechte

- Der Login erfolgt mit Benutzername und Passwort.
- Für den Einstieg ist ein einfacher Adminaccount mit vollständigen Berechtigungen vorgesehen.
- Die Spielverwaltung unterstützt mehrere Nutzeraccounts mit jeweils einem eigenen aktiven Spiel. Es gibt vorerst keine Unterscheidung nach Rollen. Die zunächst gewünschten Rollen „Admin“ und „Quizzer“ sind zurückgestellt; siehe Abschnitt 10.3.
- Der Adminaccount wird in einer minimalen Variante in der Datenbank gespeichert.
- Accounts werden weiterhin vollständig direkt in der Datenbank gepflegt. Eine Benutzerverwaltung in der Oberfläche ist nicht vorgesehen.
- Ein Loginbildschirm ist vorgesehen.
- Der Admin darf Quizvorlagen verwalten und Quizinstanzen starten und moderieren.
- Teammitglieder benötigen für die Buzzerseite keinen eigenen Benutzeraccount.
- Das Moderator-Cheatsheet ist ebenfalls ohne Login über seine eigene UUID erreichbar. Das Aufdecken per Klick verhindert versehentliches Mitlesen, ist aber keine Identitätsprüfung.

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

Die folgenden Anpassungen sind abgestimmt und zusammen mit dem zusätzlich gewünschten Formular-Editor umgesetzt. Sie ergänzen beziehungsweise ersetzen die entsprechenden Anforderungen des ersten Entwurfs.

| Thema | Entscheidung |
| --- | --- |
| Endgültig unbeantwortet schließen | Warnsymbol, dezente Signalfarbe und Bestätigungsdialog; Abbrechen des Dialogs verändert keine Frage. |
| Antwortvorschau | Separates Icon ausschließlich auf deaktivierten, bereits abgeschlossenen Kacheln. Es zeigt Antwort und Nachweis ohne Änderung von Punkten oder Spielzustand. |
| Moderator-Cheatsheet | Ein eigener öffentlicher Link für das ganze aktive Spiel, der alle Fragen und Antworten sowie die Nachweislinks auflistet. Ein einmaliger Klick deckt die Liste auf. Kein einzelner Link pro Frage; der Link gilt bis Spielende oder Abbruch. |
| Zugriff auf das Cheatsheet | Moderator-Icon auf der Tafel und bei der Anzeige des zuerst buzzenden Teams. Popup mit spielweitem QR-Code und anklickbarem Link für ein neues Fenster beziehungsweise einen neuen Tab. |
| Menü | Einklappbar mit dauerhaft erreichbarer Möglichkeit zum erneuten Einblenden. |
| Schwierigkeitsstufen | Eine bis sechs Stufen, gleich viele in allen Kategorien desselben Quiz. Punktwerte 100 bis maximal 600 in Schritten zu 100. |
| Teamname am Buzzer | Der Teamname wird auf der Buzzerseite angezeigt; ungültige Links zeigen weiterhin nur die Meldung über das nicht existierende Team. |
| Kachelsymbole | Unterschiedliche Symbole für korrekt beantwortet und endgültig unbeantwortet. Alte abgeschlossene Kacheln ohne genaues Ergebnis bleiben neutral markiert. |
| Titelbild-Upload | Vorerst zurückgestellt. Es werden weder Upload noch externe Bild-URLs ergänzt. |
| Formular-Editor | Einfache grafische Darstellung und Bearbeitung desselben JSON-Payloads wie im weiterhin vorhandenen Quelltexteditor. |

### 9.1 Formular- und Quelltexteditor

- Der Formular-Editor ist die Standardansicht für darstellbare Vorlagen und neue Quizze.
- Er bietet Quiztitel, Kategorieüberschriften, gemeinsame Stufenanzahl und je Stufe Fragetext, Antworttext und optionalen Nachweislink.
- Neue Entwürfe beginnen weiterhin mit einer Kategorie und vier leeren Fragen. Die Stufenanzahl ist auf eine bis sechs einstellbar.
- Änderungen im Formular erzeugen korrekt maskiertes JSON; Änderungen im JSON-Editor erscheinen nach dem Wechsel im Formular, soweit die Struktur darstellbar ist.
- Syntaxfehler, nicht darstellbare Datentypen und unbekannte Felder führen nicht zum Verlust des Quelltexts. In diesem Fall bleibt der JSON-Editor verfügbar und die Formularansicht ist bis zur Korrektur deaktiviert.
- Überzählige Kategorien oder Stufen in bestehenden Entwürfen bleiben zum Korrigieren sichtbar. Hinzufügen ist nur bis zur gültigen Grenze möglich. Das Entfernen gefüllter Kategorien oder Stufen erfordert eine Bestätigung.
- Fehlende bekannte Textfelder können als leere Formularfelder ergänzt werden. Ungleich lange Fragenlisten werden für die Darstellung durch leere Fragen bis zur höchsten vorhandenen Stufe ergänzt; vorhandene Inhalte bleiben erhalten.
- Der Validator bleibt maßgeblich für die Startbarkeit und gibt weiterhin nur „quiz ok“ oder „quiz fehlerhaft“ zurück. Unvollständige Entwürfe bleiben speicherbar.
- Lokale Beispieldateien werden nicht automatisch umgeschrieben oder in bestehende gespeicherte Vorlagen übernommen.

### 9.2 Bestehende laufende Spiele und Migration

- Bestehende Spiele und Punktestände werden erhalten.
- Vorherige Versionen speicherten pro Kachel nur einen booleschen Erledigt-Status. Daraus kann kein früheres fachliches Ergebnis rekonstruiert werden; solche Kacheln erhalten ein neutrales Symbol.
- Neue Bewertungen speichern das Ergebnis zusätzlich ausdrücklich. Bisher fehlende Ergebnisfelder können beim Laden verarbeitet und bei späteren Änderungen ergänzt werden.
- Bestehende vierstufige Spielinstanzen behalten ihre ursprüngliche Fragenzahl, auch wenn ihre ehemalige Vorlage geändert wird.
- Die explizite Migration `v02-moderator-links.sql` ergänzt eigene Moderator-Links für bestehende Spiele. Diese Links haben keine Referenz auf eine Quizvorlage und werden über die Spielzuordnung bei Spielende oder Abbruch entfernt.

### 9.3 Freigabe und Prüfung

Die Rückfragen der Änderungsrunde sind beantwortet und die Umsetzung einschließlich des Formular-Editors ist erfolgt. Rust-Tests prüfen die neuen Stufenzahlen, getrennte Ergebnisse, Antwortvorschau, öffentlichen Moderatorzugriff und die Migration bestehender Spiele. Sechs Browser-Prüfungen mit abgefangenen API-Aufrufen prüfen die neuen Oberflächen ohne Änderungen an gespeicherten Quizzen oder laufenden Spielen. Das gemeinsame Docker-Image wurde gebaut und lokal gestartet; Anwendung und Datenbank melden einen gesunden Zustand.

## 10. Neue Änderungswünsche zur vorherigen Prüfung

Status: Spielhistorie und optionale Hinweislinks sind umgesetzt. Die bisherigen Freigaben und Prüfberichte in den Abschnitten 8 und 9 beziehen sich auf den damaligen Funktionsumfang. Die frühere Entscheidung gegen eine Historie wird durch diese Änderungsrunde abgelöst. Die vorgeschlagenen Benutzerrollen werden vorerst nicht umgesetzt. Es bestehen keine offenen Rückfragen zu dieser Änderungsrunde.

### 10.1 Spielhistorie

Gewünscht:

- Ergebnisse abgeschlossener Spiele werden dauerhaft gespeichert und in einer Spielhistorie abrufbar.
- Ein Eintrag enthält das Datum des Spielabschlusses, den Quiznamen sowie die Teamnamen und deren endgültige Punktestände.
- Die Teamnamen und Punktestände können gemeinsam in einer JSON-Spalte gespeichert werden. Separate Tabellen für historische Teams sind nicht erforderlich.
- Es geht um abgeschlossene Ergebnisse, nicht um das Wiederaufnehmen abgeschlossener Spiele oder das Speichern vollständiger Fragen- und Antwortverläufe. Abgebrochene Spiele sind von diesem Wunsch nicht umfasst.

Technische Ausgestaltung:

- Eine eigene Ergebnistabelle enthält eine ID, den zugehörigen Nutzer, den Abschlusszeitpunkt, den Quiznamen als Kopie und die Teamliste als JSONB. Damit lassen sich Einträge nach Nutzer und Datum abfragen, ohne die Teamliste relational aufzuteilen.
- Das Ergebnis wird innerhalb derselben Datenbanktransaktion gespeichert, die das aktive Spiel beendet und entfernt. Ein Abschluss darf weder einen verlorenen noch einen doppelten Historieneintrag erzeugen.
- Der Eintrag bleibt unabhängig von der Quizvorlage und der entfernten aktiven Spielinstanz erhalten. Die bisherigen Buzzer- und Moderatorlinks werden bei Spielende weiterhin ungültig.
- Bereits vor Einführung der Historie abgeschlossene Spiele können nicht rekonstruiert werden, da der bisherige Stand diese Spielinstanzen löscht.

- Die Historie gehört zum jeweiligen Benutzeraccount. Jeder Nutzer darf ausschließlich die eigenen Spielergebnisse abrufen. Diese Einschränkung wird auch im Backend durchgesetzt; ein accountübergreifender Zugriff ist nicht vorgesehen.
- Die Ansicht „Spielhistorie“ ist über das Menü erreichbar und zeigt die neuesten Ergebnisse zuerst. Je Spiel werden Quizname, Datum und Uhrzeit sowie die Teams mit Punktzahl, Rang und ergänzenden Balken angezeigt. Gleiche Punkte bedeuten gleichen Rang; negative Punktestände bleiben erhalten.
- Die Schemaerweiterung erfolgt über das explizit registrierte SQL-Skript `v03-game-results.sql`. Der angemeldete Nutzer ruft seine Ergebnisse über `GET /api/games/history` ab; eine fremde Nutzer-ID ist dafür kein Eingabeparameter.

Aufwandseinschätzung: überschaubare Erweiterung mit einer Migration, dem Speichern beim Spielabschluss, einem Lese-Endpunkt und einer Historienansicht. Die JSONB-Teamliste passt zum gewünschten Umfang.

### 10.2 Optionale Hinweislinks

Gewünscht:

- Je Frage kann genau ein optionaler Hinweislink hinterlegt werden. Eine Liste mehrerer Hinweislinks ist nicht vorgesehen; bei Bedarf kann der Link auf eine externe Linkübersicht verweisen.
- Vorhandene Hinweislinks werden unter der zugehörigen geöffneten Frage angezeigt und öffnen ihr Ziel in einem neuen Fenster beziehungsweise Tab.
- Hinweislinks sind von den bisherigen Nachweislinks getrennt: Hinweise stehen schon während der Beantwortung zur Verfügung; die Anzeige eines Nachweises folgt weiterhin dem bisherigen Antwortablauf.
- Formular-Editor, JSON-Quelltext, Validator und die Kopie der Vorlage in einer Spielinstanz berücksichtigen den optionalen Hinweislink. Das Fehlen eines Hinweislinks macht eine Vorlage nicht ungültig.
- Das JSON-Feld heißt `hint_link`; es darf fehlen, `null` oder leer sein. Für gesetzte Links werden wie bei Nachweisen HTTP- und HTTPS-Adressen akzeptiert. Das bestehende Feld `link` bleibt der Nachweislink.

Aufwandseinschätzung: kleine Erweiterung ohne zusätzliche Datenbanktabellen für Hinweise.

### 10.3 Benutzerrollen und Accountpflege

- Die Rollen „Admin“ und „Quizzer“ sind vorerst zurückgestellt. Es werden weder ein Rollenfeld noch eine Unterscheidung der Berechtigungen nach Rollen ergänzt.
- Die vorher vorgeschlagene Rechteverteilung gehört nicht zum aktuellen Umsetzungsumfang.
- Accountpflege erfolgt weiterhin vollständig direkt in der Datenbank. Eine Oberfläche für Accountanlage, Passwortpflege oder Rollenzuweisung wird nicht ergänzt.
- Die Zuordnung aktiver Spiele und historischer Ergebnisse zum jeweiligen Nutzer bleibt maßgeblich. Jeder Nutzer greift nur auf die eigenen Spiele und Ergebnisse zu.
- Die öffentlichen Buzzer- und Moderatorzugänge bleiben wie bisher über ihre spielbezogenen UUIDs erreichbar.

### 10.4 Umgang mit lokalen Entwicklungsdaten

- Bis auf Weiteres dürfen Daten der lokalen Docker-Entwicklungsumgebung bei der Umsetzung verloren gehen. Dies umfasst ausdrücklich manuell eingepflegte Quizvorlagen und aktive Spiele.
- Es sind keine zusätzlichen Datenübernahmen, Bestandsdatenmigrationen oder Kompatibilitätsschichten erforderlich, nur um diese lokalen Daten zu erhalten. Falls für eine Änderung sinnvoll, darf die lokale Entwicklungsdatenbank neu aufgebaut werden.
- Diese Freigabe erfordert kein vorsorgliches Löschen; ein Zurücksetzen ist eine mögliche Umsetzungshilfe bei Bedarf.
- Die Freigabe gilt ausschließlich für die lokale Docker-Entwicklungsumgebung. Um Backups im Produktivsystem kümmert sich der Nutzer selbst; daraus folgt keine Freigabe zum Löschen produktiver Daten.
- Die bisherigen Erhaltungszusagen für lokale Bestandsdaten, insbesondere in Abschnitt 9.2, sind für künftige Entwicklungsänderungen damit aufgehoben. Die fachliche Unabhängigkeit neu gestarteter Spiele von späteren Vorlagenänderungen bleibt bestehen.
- Das vereinbarte Verfahren für Schemaänderungen mit explizit eingebundenen SQL-Skripten bleibt bestehen; zusätzliche Logik zur Rettung lokaler Altdaten ist nicht erforderlich.

### 10.5 Umsetzung und Prüfung

- Rust-Tests prüfen den optionalen Hinweislink, seine Validierung und die Sichtbarkeit vor der Auflösung bei weiterhin verdeckter Antwort.
- PostgreSQL-Integrationstests prüfen die Speicherung beim Abschluss, den Erhalt nach Vorlagenlöschung, die Beschränkung auf den eigenen Account, wiederholte Abschlussanfragen ohne doppelte Ergebnisse sowie den Abbruch ohne Historieneintrag.
- Browser-Prüfungen mit abgefangenen API-Aufrufen prüfen die Historienansicht einschließlich gleicher Ränge, negativer Punkte, doppelter Teamnamen, leerer Historie, Fehlerbehandlung und Accountwechsel. Weitere Prüfungen decken den Formular-/JSON-Abgleich der Hinweise und das Öffnen im separaten Fenster ohne Aufdecken der Antwort ab.
- Sieben Rust-Tests, zwei PostgreSQL-Integrationstests und siebzehn Browser-Prüfungen sind erfolgreich. Clippy und der gemeinsame Docker-Build sind ebenfalls erfolgreich.
