# HTTPS event traces from Lab-019

Observed on BIG-IP **21.1.0.4, build 0.0.3**. Each case used one fresh frontend HTTPS connection and returned the same synthetic HTTP response.

| Backend | Configured profile contexts | Observed event sequence |
| --- | --- | --- |
| Plain HTTP | TCP and HTTP in all context, Client SSL clientside | CLIENT_ACCEPTED → CLIENTSSL_HANDSHAKE → HTTP_REQUEST → SERVER_CONNECTED → HTTP_RESPONSE |
| HTTPS with TLS 1.3 | TCP and HTTP in all context, Client SSL clientside, Server SSL serverside | CLIENT_ACCEPTED → CLIENTSSL_HANDSHAKE → HTTP_REQUEST → SERVER_CONNECTED → SERVERSSL_HANDSHAKE → HTTP_RESPONSE |

In both cases, the iRule reported TCP and Client SSL present at CLIENT_ACCEPTED, HTTP present at HTTP_REQUEST, and TCP present at SERVER_CONNECTED. At SERVER_CONNECTED it reported Server SSL absent for the plain backend and present for the TLS backend.

The responder independently confirmed plaintext and TLS 1.3, respectively. Counters recorded one frontend connection per virtual, two frontend software handshakes and one backend software handshake. The plain-backend rule omitted the SERVERSSL_HANDSHAKE handler. Earlier native validation of that clear virtual recorded a requirement for an associated Server SSL or persistence profile when the handler was declared.

Use these observations alongside the [profile table](../maps/profiles.rs) and [event table](../maps/events.rs) as evidence for these two configurations on the recorded build. The sequence describes the observed handlers in these two requests.

## Provenance

- Evidence identifier: TrafficMap-Lab-019
- Evidence manifest SHA-256: a26f44f751e8d9fe51cc0aaaf8191964bb4c4f64700ca5ee9d6f5b02d0c3a02a
