# The apostrophe survives

*An SML fantasy for Organon Studio*

I would like to begin the first class in the Logic of Experience by giving
the student a fair chance to catch me in a mistake.

I put a blue cup on the table. On the screen I type

```lisp
'cup
```

I ask the student to watch very closely. I break the cup.

“What survived?”

“The apostrophe.”

I think we have our first contributor to the language.

## A very expensive way to learn one pronoun

In [Abhidharmakośa VI.4](../../../reality/src/logos/kosa-logic/06-marga/VAK_6.04.md#8-logical-determination)
the example is a pot. The little word that interests us is *tad*. After
the division, does Cognition of **that** still arise? A student who points
to a shard has given excellent evidence that something is cognized. I
could write an entire recognition system, train it on a million pictures
of pottery, and earn a very good score for giving precisely that answer.

What question did I teach it to answer?

I ask the student to open my experiment. She selects the word *that*
in the translation. Studio lights up the place in the program where I
named the object before division. She expects a second light where I
specified what counts as an answer afterward. There is none.

“You’ve asked whether I can still see anything at all.”

She binds the second term to the first. The answer changes. The shards
have stayed exactly where they fell.

This is my first wish for SML. **A scientist should be able to conduct
an experiment on the question itself.**

That afternoon in Studio is imaginary. There is a little of it you can
try this morning.

## Two readers agree

Open [Typed sets in Studio](../../../model/examples/studio/README.md#typed-sets-and-functions).
Leave the scores alone. Select **Token ID** and **Both**. The two readers
agree on one occurrence, the word “concept.” Now select **Word**.
They agree on “concept” and “judgment.”

Ask each reader to put a finger on “judgment.” One points to the second
token, the other to the third.

Let *A* and *B* be the sets of occurrences the readers marked. Let *w*
give the spelling of an occurrence. We have just put two perfectly good
mathematical expressions on the screen.

$$
w[A \cap B] \qquad\text{and}\qquad w[A] \cap w[B]
$$

On the left we have to find a single occurrence that satisfies both
readers. On the right each reader can furnish a witness of her own.
“Judgment” is the difference a witness makes.

I want the student to be able to pick up either expression, carry it into
a new study, and give it a name. She calls the first one *reading
together* and the second *agreeing on vocabulary*. In ten minutes she has
made two instruments of research. Tomorrow a philologist can use them to
ask whether two commentators are disputing the same passage.

There is a theorem here too. The left side is always contained in the
right. Take the token that witnessed membership on the left. It will do
twice. For the converse we would have to turn two witnesses into one.
Our six tokens have already furnished a counterexample. Change intersection
to union and try the argument again.

That is how I would like a Database Theorem to enter an ordinary lesson.
By the time we open HOL, somebody in the room wants the proof.

## A language small enough to belong to an experiment

I like Lisp very much until I have to do arithmetic in it.

Let SML be our Systematic Model Language. Let RSX be the part of it in
which we can compose expressions, quote them, store them in Collections
and take them apart again. *Remote S-Expressions* began as a joke. The
best word in the joke may be *remote*. I want to send a colleague a
question she can open, examine and change.

Here is how I imagine our two readers writing their first little language.
The fragments from here on are proposed notation.

```text
(study Readings
  (given A, B : Set<Token>)
  (given w : Token → Word)

  (define together(A, B)   := w[A ∩ B])
  (define vocabulary(A, B) := w[A] ∩ w[B])

  (experiment Agreement
    (hold A B w)
    (compare together(A, B) with vocabulary(A, B))
    (inspect witnesses)))
```

The outer forms have the composability of Lisp. Inside a mathematical
expression I want the freedom I remember from Macsyma. I can write
`pairs(n) := n * (n - 1) / 2`, ask for `expand(pairs(n + 1) - pairs(n))`,
and get back `n`. I can keep that answer symbolic until I know how many
suppliers are in Oregon. The new supplier makes one new pair with every
supplier already there.

I want something of S in the way a statistician can sit down and write
`yield ~ variety * soil`. A reader of the Kośa might want a form called
`(follow tad)`. Each deserves an editor that speaks the language of the
investigation. Each deserves to know exactly what that language did.

Here is the bargain between our **Genera DSL and Species DSL**. The
general language gives us the means to define a comparison. The
particular science gets to say what counts as a witness. Our readers
can wrap their entire experiment in a macro and hand it to a colleague.

```text
(agreement Translators Commentators by passage)
```

Select the word *passage* and Studio should show who divided the text,
which edition they used and what happens when a quotation straddles
two passages. Open the macro and we are back among sets, functions
and witnesses. The Catalog keeps the edition of the macro used in
the study, including the definitions it depended on. If we revise
*agreement* next Thursday, I want to be able to read Wednesday's paper
on Friday.

There is a lovely precedent for taking the pupil seriously in
[Kośa I.20](../../../reality/src/logos/kosa-logic/01-dhatu/VAK_1.20.md#6-philosophical-translation).
Even the question of why there are three teachings leads us to consider
the differences in the people being taught.

## A job for RustScript

I would keep the name. I want to be able to sit down in Rust and write
an experiment as directly as I can write one at the Studio prompt.

In our [RustScript recognition study](../../examples/dataset_mf_plan_factorial.rs)
the three spellings are *Apple.*, *Word.* and *Apple*. The first two
have periods. The last is the name of the company. We vary two rules,
lowercasing and removal of the final period. Leave the periods in place
and lowercasing costs us the company. Strip the periods and lowercasing
still costs us the company, but gains us two common nouns. One loss in
the first trial pair, one net gain in the second. The average effect of
lowercasing is zero.

Imagine the statistician clicking on the zero and asking to see the
occurrences it took to make it.

That click is worth keeping in mind while designing the whole language.
The [Kernel](../../src/collections/dataset/README.md#factorial-designs)
can already give us the individual observations and the interaction.
We can afford to wait for StatFrame to take up professional regression
and analysis of variance. We need the way back from the zero to Apple
on the first day.

RustScript can remain the language of the Collections programmer working
close to the Kernel. SML names the scientific undertaking we share.
RSX gives expressions a life between environments. I would start the
Designer entirely in TypeScript. Let the first expression run locally.
When the Collections API can accept that expression, let the researcher
open the macro, read the typed expansion in TSJSON and send it to the
Kernel. I would ask each evaluator to show its witnesses. Two screens
saying “yes” would scarcely satisfy our student by now.

I want a round trip. GQL finds the occurrences for an SML experiment.
The experiment leaves a graph of its own. Now ask GQL which Features
the judgment depended upon. The Rust study already makes both trips.
Imagine posing the second query by touching the zero.

The order matters. First give the expressions types. Then let us match
their patterns. Then let a planner choose how to execute them. Both
expressions for agreement have the very same result type, `Set<Word>`.
A planner swapping one for the other on the strength of that fact
would have produced a very efficient mistake.

## A second life for the Model

There is a splendidly modest description at the head of
[AgentModel](../../../model/src/sdsl/agent-model.ts). It calls the Model
the Agent's interpretation of FactStore.

Consider what it would mean to store the *interpretation*. I want to
open a finding, recover the observations available at the time, read
the expression that selected the witnesses and try another reading.
A new reading of old evidence and a new observation under the old
reading are two different events in the life of a science. An
Experiential FactStore ought to let us tell which one happened.

We can begin with [Prisma Records](../../../model/examples/studio/prisma/schema.prisma).
Our [Supplier study](../../../model/examples/studio/app/model/supplier-dashboard.ts)
already holds one snapshot of the located suppliers fixed while we
change the meaning of *same place* from state to city. The records
provide addresses. We supply the relation. A student can reasonably
ask us to defend both the relation and our decision to exclude an
address we could not read.

I want to follow a BaseFrame Path back to the records. In the
MetaFrame the **Model** says what we are studying, the **Feature**
expresses the determination at issue and the **Plan** orders the rounds
of Fit and Predict. Establish the predicate. Apply the predicate. Keep
the grounds of its admission available when we examine the consequence.
In the [working Rust API](../../src/collections/dataset/plan/prediction.rs)
we can already retain a fitted MetaFrame and apply it to fresh cases.
Fit can establish that an authored rule applies to these observations.
Its author still owes us a reason for choosing the rule.

Now we can give TSX something interesting to do.

```tsx
<Investigation study={agreement}>
  <Observe expression={together} />
  <Observe expression={vocabulary} />
  <Inspect selection={difference} show="witnesses" />
</Investigation>
```

A colleague might want a printed concordance. I want two fingers on
two occurrences of “judgment.” Both of us should be able to use the
same TypeScript study. RSX carries the dependencies of the determination.
TSX composes the Agent's perspectives on it. Graphics gives a perspective
visible form.

The Generator can attend to MVC when it constitutes the application.
Let a Component Script specify how to put an investigation into the
hands of a reader. Leave the mathematics free to develop on its own.
I would hate to have to hire a Controller every time I intersect two sets.

## The blue of the cup

By now somebody will have asked why the cup had to be blue.

I want the whole of the [Dhātu and Indriya Nirdeśas](../../../reality/src/logos/kosa-logic/essays/technical-expressions-vol-i.md)
in this laboratory. Follow the eye from the account of the
[Faculty and its Meaning](../../../reality/src/logos/kosa-logic/01-dhatu/VAK_1.09_bhasya.md)
into the [dispute over who sees](../../../reality/src/logos/kosa-logic/01-dhatu/VAK_1.42_bhasya.md#4-movement).
Put a wall in the way. Replace it with glass. Which explanation of the
screened Form survives the substitution? Let the student choose the
speaker whose argument she wishes to pursue. A commentary with several
voices makes a very poor answer key and an excellent laboratory.

In [Indriya II.2](../../../reality/src/logos/kosa-logic/02-indriya/VAK_2.02_bhasya.md)
the objection becomes more difficult. If apprehension depends on Visible
Form as well as on the eye, why give the eye the standing of a Faculty?
The reply invites us to follow differences of sharpness and dullness
through the apprehension of different Forms. We have moved from asking
what enters into an experience to asking what exercises governing
efficacy in it. A list of dependencies alone could never have told us
which question we were asking.

Now listen to the distinction reported in the
[Bhāṣya on III.30](../../../reality/src/logos/kosa-logic/03-loka/VAK_3.30_bhasya.md#L183-L191).

> Eye-Cognition cognizes blue, but not ‘blue.’ Mind-Cognition cognizes blue
> and also cognizes ‘blue.’

There is our apostrophe again.

A blue shard lies on the table. A student can still say truly that the
cup was blue. In the [Vaibhāṣika analysis presented at VI.4](../../../reality/src/logos/kosa-logic/06-marga/VAK_6.04_bhasya.md#6-the-two-analytic-tests),
one could also speak truly in saying there was a pot. The very dependence
that makes conventional designation possible explains how division can
bring pot-Cognition to an end. The positive inquiry into *paramārtha*
asks what remains discernible in its own nature through the relevant
analysis. A surviving patch of blue gives us occasion to undertake that
inquiry. The student still has the work of discrimination to do.

## A turn of the wheel

Here is our own speculative step. I would like the Generator to become
a Model of Kriyā and Karma. Before acting we can make our proposed
activity intelligible to ourselves. After acting we find ourselves
among its consequences. One of those consequences may be the discovery
that we taught the instrument to ask the wrong question.

In our reading of the DharmaChakra, the unity of those movements is
already presupposed when a consequence can become a condition of the
next act. In [Kośa VI.49](../../../reality/src/logos/kosa-logic/06-marga/VAK_6.49.md#9-interpretive-note)
we found an exacting image for that turn. A ground attained as an exit
from below can itself become the ground from which release is sought.

So let the student turn Oculus upon our own Feature Grammar.
We learned from NLTK how to carry a distinction through a grammar into an expression
whose interpretation we can examine. Now let her select the rule by
which our instrument accepted a shard as an answer. Let her revise it.
Give her the earlier reading, the new one and the passage that occasioned
the dispute. Let her tell us what warrants the change.

In the language of [Oculus](Oculus.md#current-orientation), presenting
the result is Seeing. The Agent who receives it is the Seer. The
Kernel owes us the evidence. The Agent owes us an account of its own
choices. Logic asks whether the conclusion follows. For me the
decisive test of conceptual validity is whether she can use all three
to show her teacher exactly where he went wrong.

That would be my first afternoon of work on the RSX Designer. Begin
with the [six tokens](../../../model/examples/studio/app/model/metaframe-sets.ts)
we already have. Make one definition of *agreement* editable. Let the
student save both readings, close Studio and come back tomorrow. When
she selects “judgment,” let Studio light up the two occurrences. Ask
her which claim she is willing to sign.

The [opening of the Kośa](../../../reality/src/logos/kosa-logic/01-dhatu/VAK_1.02_bhasya.md)
allows even a treatise to bear the name Abhidharma by virtue of the
attainment it serves. That leaves room for a very high ambition for
an instrument of instruction, and a very modest estimate of what the
instrument itself has attained.

The goal is to teach the Abhidharma and the DharmaChakra as the Logic
of Experience.

**The Paramārtha shines when Experience is mastered.**
