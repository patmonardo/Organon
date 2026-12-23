(* #use "gds/examples/dataset_mf_determination.ml";;
   The observable is the row answer. The type B may include an explicit
   unknown answer. This says nothing about equality of Model commitments,
   admission records, execution order or the Rust implementation. *)

(* A Model and a Feature can replace one another in every pure row test
   on u exactly when their answers agree there. In the reverse direction
   a single test comparing the answer with m x distinguishes any mismatch. *)
let BF_MF_DETERMINATION = prove
 (`!(u:A->bool) (m:A->B) (f:A->B).
      (!x. x IN u ==> m x = f x) <=>
      (!test:A->B->bool.
          {x | x IN u /\ test x (m x)} = {x | x IN u /\ test x (f x)})`,
  REPEAT GEN_TAC THEN EQ_TAC THENL
   [DISCH_TAC THEN GEN_TAC THEN REWRITE_TAC[EXTENSION; IN_ELIM_THM] THEN
    GEN_TAC THEN ASM_CASES_TAC `(x:A) IN u` THEN ASM_SIMP_TAC[];
    DISCH_THEN(MP_TAC o SPEC `\(x:A) (answer:B). m x = answer`) THEN
    REWRITE_TAC[EXTENSION; IN_ELIM_THM] THEN MESON_TAC[]]);;

(* A derived Feature can use the current row as well as its provider's
   answer. Every disagreement downstream has a disagreement upstream when
   both Plans apply the same function to the same row. *)
let BF_MF_DERIVED_DISAGREEMENTS = prove
 (`!(u:A->bool) (m:A->B) (f:A->B) (derive:A->B->C).
     {x | x IN u /\ ~(derive x (m x) = derive x (f x))}
     SUBSET {x | x IN u /\ ~(m x = f x)}`,
  SET_TAC[]);;

(* For known Boolean answers, the startled condition masks precisely the
   upstream disagreements on encounters outside the startled set. *)
let BF_MF_CONDITIONAL_DISAGREEMENTS = prove
 (`!(u:A->bool) (m:A->bool) f startled.
     {x | x IN u /\ ~((m x /\ startled x) <=> (f x /\ startled x))} =
     {x | x IN u /\ ~(m x <=> f x)} INTER startled`,
  SET_TAC[]);;
