# Regole per gli agenti (Claude Code, Codex e altri)

Valgono per ogni intervento su questo repository.

- Rispondere all'utente in italiano. Codice, commenti e messaggi di commit in inglese; testi dell'interfaccia in italiano come chiave di traduzione.
- Leggere [docs/PLAN.md](docs/PLAN.md) prima di iniziare. Una funzione proposta non va descritta come implementata; usare **Da verificare** per ciò che non è stato provato.
- **Mai leggere, copiare o modificare le cartelle reali dei giochi** durante sviluppo e test: solo radici finte in directory temporanee con file sintetici. Una prova su un PC reale richiede l'autorizzazione esplicita dell'utente.
- Nessun file che possa contenere credenziali o token (per esempio `loginusers.vdf`, `config.vdf` di Steam) nelle definizioni dei giochi, nei test, nei log o nei commit.
- Interventi piccoli e limitati allo scopo, gestione esplicita degli errori, niente `unwrap` su input esterni, dipendenze solo se motivate.
- Workflow: branch, pull request, CI verde; il merge lo decide l'utente.
- Documentazione aggiornata nello stesso intervento che cambia il comportamento.
