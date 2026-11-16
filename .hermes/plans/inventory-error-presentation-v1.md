# Inventory error presentation — selected operator convention

Status: selected implementation decision before generation, not implemented whole-checker acceptance. No generated application has been dispatched. This is not a new user wording request or a retroactive interpretation of an older run.

## Effective contract

Keep `inventory-reservations-contract.md` unchanged as the original requirements. For the future opt-in inventory delivery, add the exact companion `inventory-error-presentation-v1.json` bytes as operator-selected presentation requirements. Both builder and independent evaluator must receive the identical content and SHA-256 before any coding dispatch. The effective contract is the original plus this expressly labeled convention; do not claim the original prescribed these words.

- For invalid item names, invalid stock quantities and invalid reservation quantities, the visible status text is `Invalid input`.
- For insufficient stock, the visible status text is `Insufficient available stock.`.
- The future strict adapter must read rendered `inner_text()` and explicitly strip surrounding whitespace before exact matching, including for conflict. The existing invalid-input observer retains raw before/after strings and strips only to test nonblankness; its legacy behavior stays unchanged. The matcher itself performs no normalization, substring, keyword, template or language inference.
- The first three messages may already be visible, repeat unchanged, remain after success, or accompany disabled invalid controls. Client-side rejection remains valid; HTTP422 is not mandatory.
- Preserve the original conflict-specific changed-status requirement, nonmutation checks and successful recovery. Add capture of the actual conflict message when the strict policy is integrated.
- A meaningful message outside the selected map is nonconformance to this convention, not proof of failure under the original/legacy contract.

## Authority and admission

A candidate cannot choose its policy, expected digest or approval. Freeze the selected policy outside candidate ownership with the evaluator/configuration/import closure and full mandatory requirement/check mapping. Native plan/spec context must carry the same exact selected requirements. Missing/malformed/mismatched policy or missing scenario coverage blocks the selected whole-checker before generation; it never grants a corrective call.

The matcher only demonstrates conformance to preselected error presentation on the measured cases. It does not prove universal natural-language meaning, message freshness/causality, every input, or absence of transient writes. Retained old observations and semantic-review flags remain unchanged.

## Remaining gates

Implement and test the small strict matcher; integrate it only in the new opt-in inventory runner/browser path while preserving legacy defaults; qualify real browser positives and negatives including conflict text and retained/client-only diagnostics; freeze the complete checker and effective contract. Neither a policy file nor a pure matcher pass installs any of these consuming gates.

The original failed/unknown `final_command` remains terminal. No manual promotion, replay, late approval rehabilitation, extra model call, new supervisor or bypass publication is authorized by this convention.
