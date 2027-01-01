# Fictional examples

These are invented communication examples, not actual records, designs, methods, procedures or technical instructions.

| Context | GP-H | GP-A body |
|---|---|---|
| Pull request | PR 14 ready for review. Tests passed. | `rev software.pr=requested{id="14"}; val software.test=pass` |
| Chip design | Design review requested. Verification not yet tested. | `rev semiconductor.design=requested; val semiconductor.verification=untested` |
| Manufacturing | Inspection passed. Shipment needs sign-off. | `val manufacturing.inspection=pass; dep manufacturing.shipment=signoff` |
| Science | Hypothesis proposed; replication needed. | `hyp science.hypothesis=proposed; req science.replication=required` |
| Finance | Forecast is an estimate, confidence not stated. | `est finance.forecast=1200[USD]` |
| Business operations | Delivery blocked pending approval. | `dep operations.delivery=approval; appr delivery=requested{scope="delivery"}` |
| Design | Draft submitted; feedback requested. | `chg design.draft=submitted; ask design.feedback=requested` |
| Research | Source recorded; claim unverified. | `ref research.source="urn:example:source:1"; val research.claim=untested` |
| General | Review complete, next step handoff. | `rev general.review=completed; next handoff=prepare` |

## Claims and uncertainty
```gp
est duration=6[day]{uncert=1[day],basis="illustrative estimate"}; obs duration=7[day]{src="urn:example:record:2"}
```
A stated estimate is not an observation; both values are retained.

## Decision and approval are different
```gp
dec proposal=selected{state=proposed}; appr proposal=requested{scope="review only"}; ack message=received
```
No authority is granted by this communication.

## Collaboration
```gp
ask review="report outstanding items"
ack review=received
res review=partial{why="one item requires evidence"}; next review=collect
```
Separate lines represent separate messages. This example contains no actual project information.

## Correction
```gp
sup finding.2=finding.1; obs finding.2="revised observation"{src="urn:example:document:2"}
```
An explicit supersession does not silently erase prior records.

## Pack vocabulary examples

| Pack | GP-A | Intent |
|---|---|---|
| Software | `ask software.rollback=review` | Request a review of a proposed reversion. |
| Semiconductor | `appr semiconductor.waiver=requested{scope=review}` | Record a request for approval within the stated scope. |
| Manufacturing | `obs manufacturing.lot=sample-a` | Report a fictional lot identifier. |
| Science | `note science.control=baseline` | Identify a comparison condition. |
| Finance | `est finance.variance=2.00[%]` | State an estimate with its explicit unit. |
| Operations | `dep operations.contingency=assessment` | Record a prerequisite for the fallback plan. |
| General | `risk general.blocker=delay` | Report a possible impediment. |
| Design | `rev design.prototype=requested` | Request review of an exploratory artifact. |
| Research | `ref research.citation="urn:example:source:4"` | Point to a fictional source. |
