# Capability F: acceptance policy amendment

Approved by the user on 2026-10-28 and activated in session Alignment charter
version 2. This policy governs the remaining Capability F checkpoints. It
supersedes the earlier member timing gate and the stop on Phase V development;
the original failed measurements and reports remain historical evidence.

## Member-reference performance

For the existing fixed-corpus **member-reference** journeys, each warm-service
request must meet its absolute ceiling:

| Journey | Warm-service ceiling |
| --- | ---: |
| annotated-member | 7,000 ms |
| contextual-member | 7,000 ms |
| jsx-member | 4,000 ms |

These ceilings replace the original warm-service 1.5×-C-N0 timing gate for
these three member-reference journeys only. Compare each measured request
against its ceiling; averaging does not replace per-request acceptance. The
multi-second budgets explicitly supersede the operating envelope's general
100–200 ms warm-query expectation for these large-project member searches.

Direct member queries retain the original ceiling of 1.5× their corresponding
C-N0 observations. Cold service initialization remains a separately reported
observation. Type-query journeys with the same fixture names are non-member
queries and retain their original requirements.

## Sequencing and outstanding validation

Completing the remaining functionality is the priority. Resume Phase V in
bounded, tested and reviewed increments, beginning with V1's vertical slice
through the library and CLI. Further member-performance investigation and
per-generation semantic caching are not prerequisites for this implementation;
the latter remains deferred.

The existing non-member BackendModelInfo construction-search timing breach
remains an unresolved final-validation obligation, but no longer blocks
development of the remaining functionality. Neither C-N1 nor Capability F is
complete merely because development may proceed. Final acceptance still needs
measurements assessed against this policy and closure of the unchanged
obligations.

Correctness, explicit unsupported-case reporting, exact names and identities,
failure semantics, existing request/resource controls, the **2,471,798,784-byte
settled-footprint ceiling**, and all non-member performance requirements remain
unchanged. This amendment authorizes no commit, merge or release.

## Evidence handling

Keep the original measurements, failed verdicts and reports intact, including
both C-N1 attempts and the subsequent diagnostic and design checkpoints. Their
original gates and Phase V stop statements describe the policy at that time.
This separate amendment changes future acceptance and sequencing; it does not
turn those historical failures into passes or claim a new measurement. Future
checkpoint reports must cite this amendment, retain raw per-request timings,
distinguish cold startup, and apply the member-specific ceilings only to the
three warm member-reference journeys above.
