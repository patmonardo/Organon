# Science of Principles: an NLTK seed from Dhātu 1.39–1.42

This is an essay seed for an executable reading of the Dhātu system. Its material is the reviewed kārikā Grammar and Logic work, with the Bhāṣya supplying arguments, examples, and attributed positions. It proposes a method; it does not revise either text. The philosophical claim is ours: these verses can be read as a science of how a Principle is determined through its proper work.

**Layer:** Logic, supported by the linguistic and evidentiary work of the Kernel. **Target:** conceptual validity, answerable to the Sanskrit witness and to the coherence of the whole passage. An Agent may carry the inquiry across verses, but cannot replace a derivation with its preferred interpretation.

## The passage

The eighteen *dhātus* initially look like a list. Verses 1.39–1.42 instead make their operation visible:

1. **1.39 — Work.** *Sabhāga* marks a Principle in relation to its proper operation. A Visible Form may be available to several streams, while one Eye belongs to one stream. The same field can therefore be operative for one observer and inoperative for another.
2. **1.40 — Correction.** Dharmas are classified by what can be abandoned through seeing, what requires cultivation, and what is not abandoned. Opposing the path alone does not determine the class; exclusions and the sixth Essence matter.
3. **1.41 — View.** The Eye is called view through disclosure of Visible Form. An eightfold portion of the Dharma Principle is view through discrimination. *Prajñā* accompanying the five sensory Cognitions does not ascertain and therefore does not qualify for the latter sense.
4. **1.42 — Seer.** The text asks whether the functioning Eye or its dependent Cognition sees. The wall and transparent screen test the proposed grounds. The Bhāṣya then reports a Sautrāntika refusal to posit a separate seeing agent and closes with the Kāśmīra Vaibhāṣika attribution of seeing to the Eye.

This sequence is a **formation of determinations**, not a growing inventory of things. In our Organon reading, Form supplies a presented *artha*; Faculty and Cognition enter a determinate operation; Reflection asks what counts as its work, its view, and its ground. That is the proposed relation between Rūpa and Dharma, or Being and Essence. It is a philosophical mapping, not a claim that those Sanskrit words translate as Hegel's terms.

## What the NLTK method contributes

A feature grammar first makes the verse's commitments inspectable. Number, case, agreement, negation, and scope are consequential. In 1.41, the nominative *cakṣuḥ* gives the Eye as one whole portion; the genitive *dharmadhātoḥ* restricts the other portion. The ablative *atīraṇāt* states why the *prajñā* born with the five is excluded from ascertaining view. A chart parse should show how those commitments were composed, including any competing parses, before a semantic expression is accepted.

The derived `SEM` then becomes a small first-order theory. One readable clause from 1.41 is:

```nltk-fol
all p.((Prajna(p) & BornWithFive(p)) -> -Ascertains(p))
```

Its point is modest and exact. It excludes ascertainment for that class of *prajñā*. It does not say that every use of “view” means ascertainment: the Eye's disclosure is the countercase. Nor does it prove that *prajñā* never accompanies sensory Cognition. Grammar keeps the negation attached to the right claim; logic prevents that claim from expanding unnoticed.

A finite NLTK valuation can exhibit a case satisfying this theory and a rejected case in which five-born *prajñā* is made an ascertaining view. That establishes satisfaction or failure **in the specified case**. A prover or a countermodel must separately answer whether the proposed conclusion follows from the stated premises. Textual fidelity is a third question: a valid inference from a badly transcribed or overinterpreted premise is still a bad reading.

## The necessary separation of voices

The kārikā's semantic result, Bhāṣya explanation, school position, and Organon interpretation need separate theory scopes. In 1.42, “the Eye sees” and the Sautrāntika account of dependent arising are not propositions to merge into one unqualified valuation. Each position should disclose its own premises, conclusions, and source spans. An answer may compare them; it must not report that a toy model has settled their dispute.

The formalization also needs to distinguish **kind, instance, event, and time**. An Eye can be *sabhāga* because it saw, sees, or will see. Thus `Sabhaga(eye)` cannot by itself entail `SeesNow(eye, form)`. Likewise, a Form's operative status can depend on the observer, while an Eye's membership in one stream does not. These distinctions are part of the Science; treating them as annotations added after the proof would lose the argument.

## The first result worth producing

A reader asks: **“Why does 1.41 exclude sensory *prajñā* from view, yet still call the Eye a view?”**

The system returns two senses of view, the grammatical grounds for the exclusion, the derived formula, the Bhāṣya's account of disclosure and ascertainment, and the boundary of the result. It can show the chart span and the valuation or proof behind its answer. The answer should remain readable without requiring the reader to decipher the chart or FOL first.

The harder second question is 1.42's glass and wall: **“What determines whether Eye-Cognition arises, and who, on each reported account, sees?”** Its answer must expose the light and support conditions and name the speaker of each claim. That would demonstrate a real passage from Grammar through Logic to a humanly usable determination.

The three standing checks are **empirical adequacy** to the witness, **reflexive consistency** between answer and derivation, and **dialectical mediation** of the positions actually present in the Bhāṣya. A successful result is an answer with inspectable grounds, not merely a parse that runs or a finite model that returns true.
