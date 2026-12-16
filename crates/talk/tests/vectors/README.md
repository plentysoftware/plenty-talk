# Test vectors from 0.20.4

Made-up data in exactly the shapes 0.20.4 writes, so the Rust apps read today's files byte for byte. Never edit a
vector to make a test pass: if Rust disagrees, Rust is wrong.

| File | 0.20.4's writer | Shape |
|---|---|---|
| `calls.json` | `TalkBackup.writeTo`: kotlinx `Json.encodeToString(List<RecentCall>)` | defaults left out (no `groupedCalls`, no `dayCode`) |
| `texts.json` | `Texting.backupTexts`: kotlinx `Json { encodeDefaults = true }` of `SmsBackup` and `MmsBackup` | property names, nulls written, `backupType` last, MMS data in Android's `Base64.DEFAULT` |
| `contacts.vcf` | `VcfExporter` (ez-vcard, vCard 4.0), plus the new `X-PLENTY-COLOUR` | CRLF lines |
| `plenty_call_extras.entries.json` | `CallExtras.setNote`'s entries (Android's `JSONObject`, key order `at`, `text`, `changed`, `n`) and the pre-0.20.0 `call_notes` | the entries of `shared_prefs/plenty_call_extras.xml`, key → value |

Part B adds the same files taken from a real 0.20.4 install filled with made-up data, next to these.
