// The fresh-install restore check (restore.yml): a test household on plenty-connect's Node server at PLENTY_TEST_URL
// with Talk turned on, and Alex's records as Alex's other phone sent them (two contacts, one pinned; two calls; three
// texts), so a phone that joins as Alex gets them on its first round. Prints the join link for the emulator
// (10.0.2.2) and writes what was sent to PLENTY_RESTORE_SENT, for Plenty Core's tools/restore_check.py to look for (with tools/restore.json).
import { pathToFileURL } from 'node:url';
import { join } from 'node:path';
import { writeFileSync } from 'node:fs';

const dir = process.env.PLENTY_CONNECT_DIR;
if (!dir) throw new Error('PLENTY_CONNECT_DIR is not set');
const { startServer, webOf, joinAs, sync, SETUP_CODE, PASS } = await import(pathToFileURL(join(dir, 'test/blackbox/lib.mjs')).href);
const { askAlex } = await import(new URL('./household-messages.mjs', import.meta.url).href);
const T = await startServer({ setup: false });
const host = T.base.replace(/^https?:\/\//, '');
const s = await T.req('POST', '/api/v1/setup', { body: { setupCode: SETUP_CODE, houseName: 'The Testers', yourName: 'Alex', passphrase: PASS, apps: ['talk'] }, headers: { Host: host } });
if (s.status !== 200) throw new Error(`setup: ${JSON.stringify(s.json)}`);
T.cookie = s.headers.get('set-cookie').split(';')[0];
const web = webOf(T);
const person = s.json.person.id;

// Alex's other phone joins first and sends what it has (made-up people only)
await web('PUT', '/api/v1/web/addresses', { home: host });
const other = await joinAs(T, 'Alex', { person, app: 'talk' });
const day = Date.UTC(2026, 11, 20, 9, 0, 0);
const contact = (given, number, starred) => ({
  name: { given, family: 'Restoreby', middle: '', prefix: '', suffix: '', display: `${given} Restoreby` },
  phones: [{ type: 'mobile', number }],
  emails: [],
  addresses: [],
  org: '',
  birthday: '',
  notes: '',
  groups: [],
  starred,
  source: '',
  colour: null,
});
const sent = {
  contacts: [
    { id: 'restore-c1', data: contact('Mo', '0400700201', true) },
    { id: 'restore-c2', data: contact('Kit', '0400700202', false) },
  ],
  calls: [
    { id: 'restore-k1', data: { number: '0400700201', type: 'incoming', start: day, duration: 75 } },
    { id: 'restore-k2', data: { number: '0400700202', type: 'missed', start: day + 3_600_000, duration: 0 } },
  ],
  messages: [
    { id: 'restore-t1', data: { addresses: ['0400700201'], type: 'in', body: 'Restore check: are you home?', date: day + 60_000, read: true } },
    { id: 'restore-t2', data: { addresses: ['0400700201'], type: 'out', body: 'Restore check: back at six', date: day + 120_000, read: true } },
    { id: 'restore-t3', data: { addresses: ['0400700202'], type: 'in', body: 'Restore check: ladder please', date: day + 180_000, read: false } },
  ],
};
for (const [c, list] of Object.entries(sent)) {
  const results = await sync(other, list.map((r) => ({ c, id: `${person}.${r.id}`, base: 0, data: r.data })));
  for (const r of results) {
    if (r.ok !== true) throw new Error(`${c}: ${JSON.stringify(r)}`);
  }
}

// TALK-03 (Plenty Connect 0.36.1): Sam asks Alex "Are you OK?" before any phone of Alex's listens, so it waits on the
// server (GET /__test/household-messages) for the phone that joins next
await askAlex(T, joinAs, person);

// the emulator's phone joins as Alex too, from the address it reaches the computer at
await web('PUT', '/api/v1/web/addresses', { home: `10.0.2.2:${new URL(T.base).port}` });
const inv = await web('POST', '/api/v1/web/invite', { person });
if (inv.status !== 200) throw new Error(`invite: ${JSON.stringify(inv.json)}`);
if (process.env.PLENTY_RESTORE_SENT) writeFileSync(process.env.PLENTY_RESTORE_SENT, JSON.stringify(sent, null, 1));
console.log(inv.json.link);
