// TALK-03, Ring a phone and I'm OK, in the Restore and Household checks (Plenty Connect 0.36.1's household messages).
//
// As a module, askAlex(T, joinAs, alex): Sam joins the test household and asks Alex "Are you OK?" before any phone of
// Alex's listens, and the test server's GET /__test/household-messages must show it waiting for Alex. Used by
// tools/restore-seed.mjs and tools/screens-household.mjs (made-up people only).
//
// Run as `node tools/household-messages.mjs check` (the Household walk, after the joined pass): with the state that
// tools/screens-household.mjs kept in PLENTY_HOUSEHOLD_STATE, nothing may still wait for Alex. The app took the
// question at its first round and acked it, and the server keeps nothing once every listening phone has it.
import { readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';

const waiting = async (base) => {
  const r = await fetch(`${base}/__test/household-messages`);
  const j = await r.json().catch(() => ({}));
  if (r.status !== 200 || !Array.isArray(j.waiting)) throw new Error(`__test/household-messages: ${r.status} ${JSON.stringify(j)}`);
  return j.waiting;
};

export async function askAlex(T, joinAs, alex) {
  const sam = await joinAs(T, 'Sam', { app: 'talk' });
  const features = (await sam.call('GET', '/api/v1/hello')).json?.features ?? [];
  if (!features.includes('household-messages')) throw new Error(`the test server has no household messages: ${JSON.stringify(features)}`);
  const sent = await sam.call('POST', '/api/v1/household-messages', { kind: 'ok-ask', to: alex });
  if (sent.status !== 200 || sent.json?.ok !== true) throw new Error(`ok-ask: ${sent.status} ${JSON.stringify(sent.json)}`);
  if (sent.json.phones !== 0) throw new Error(`no phone of Alex's should listen yet: ${JSON.stringify(sent.json)}`);
  const w = await waiting(T.base);
  if (!w.some((m) => m.to === alex && m.kind === 'ok-ask' && m.from === sam.person)) {
    throw new Error(`Sam's question isn't waiting for Alex: ${JSON.stringify(w)}`);
  }
  return sam;
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href && process.argv[2] === 'check') {
  const { base, person } = JSON.parse(readFileSync(process.env.PLENTY_HOUSEHOLD_STATE, 'utf8'));
  const left = (await waiting(base)).filter((m) => m.to === person);
  if (left.length) {
    console.error(`::error::TALK-03: the app didn't take and ack what waited for Alex: ${JSON.stringify(left)}`);
    process.exit(1);
  }
  console.log('TALK-03: Sam\'s question to Alex was taken and acked; nothing waits for Alex');
}
