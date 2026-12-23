(* Load in HOL Light with #use "gds/examples/dataset_mf_suppliers.ml";;
   u is the directory of keys, s the shortlist, and r a query scope.
   This models the key sets only. *)

let BF_MF_SHORTLIST = prove
 (`!u s:A->bool. {x | x IN u /\ s x} = s <=> s SUBSET u`,
  REWRITE_TAC[EXTENSION; SUBSET; IN_ELIM_THM; IN_INTER; IN] THEN MESON_TAC[]);;

let BF_MF_RESTRICT = prove
 (`!u s r:A->bool.
     s SUBSET u ==> {x | x IN (u INTER r) /\ s x} = s INTER r`,
  REWRITE_TAC[EXTENSION; SUBSET; IN_ELIM_THM; IN_INTER; IN] THEN MESON_TAC[]);;

(* Observations determine a predicate exactly up to agreement on u. *)
let BF_MF_AGREEMENT = prove
 (`!u p q:A->bool.
     {x | x IN u /\ p x} = {x | x IN u /\ q x} <=>
     (!x. x IN u ==> (p x <=> q x))`,
  REWRITE_TAC[EXTENSION; IN_ELIM_THM; IN] THEN MESON_TAC[]);;

(* A single prediction after composition equals the corresponding operation
   on the two predictions, for every scope u. *)
let BF_MF_COMPOSE = prove
 (`!u p q:A->bool.
     let a = {x | x IN u /\ p x} in
     let b = {x | x IN u /\ q x} in
       {x | x IN u /\ (p x /\ q x)} = a INTER b /\
       {x | x IN u /\ (p x \/ q x)} = a UNION b /\
       {x | x IN u /\ (p x /\ ~q x)} = a DIFF b /\
       {x | x IN u /\ ~(p x <=> q x)} = (a DIFF b) UNION (b DIFF a)`,
  REWRITE_TAC[LET_DEF; LET_END_DEF; EXTENSION; IN_INTER; IN_UNION;
              IN_DIFF; IN_ELIM_THM; IN] THEN
  REPEAT STRIP_TAC THEN MESON_TAC[]);;

(* A supplier is a candidate exactly when adding that supplier strictly
   extends coverage. The catalog can include products with no supplier. *)
let BF_MF_BACKUP = prove
 (`!(offers:A->B->bool) active catalog candidate.
     let covered = {p | p IN catalog /\ ?s. s IN active /\ offers s p} in
     let expanded =
       {p | p IN catalog /\ ?s. s IN (candidate INSERT active) /\ offers s p} in
     (?p. p IN (catalog DIFF covered) /\ offers candidate p) <=>
     covered PSUBSET expanded`,
  REWRITE_TAC[LET_DEF; LET_END_DEF] THEN SET_TAC[]);;

(* Query equivalence. One Plan computes gaps once and follows offers
   backwards. The other tries adding each supplier and compares coverage.
   Extensionality lifts the membership theorem to equality of whole results. *)
let BF_MF_BACKUP_PLANS = prove
 (`!(offers:A->B->bool) active catalog.
     let cover = \team. {p | p IN catalog /\ ?s. s IN team /\ offers s p} in
     {s | ?p. p IN (catalog DIFF cover active) /\ offers s p} =
     {s | cover active PSUBSET cover (s INSERT active)}`,
  REWRITE_TAC[LET_DEF; LET_END_DEF; EXTENSION; IN_ELIM_THM] THEN
  MESON_TAC[REWRITE_RULE[LET_DEF; LET_END_DEF] BF_MF_BACKUP]);;

(* With offers and catalog fixed, adding active suppliers can only shrink
   the set of suppliers who would extend coverage. *)
let BF_MF_BACKUP_ANTITONE = prove
 (`!(offers:A->B->bool) catalog active larger.
     let cover = \team. {p | p IN catalog /\ ?s. s IN team /\ offers s p} in
     let backups = \team. {s | cover team PSUBSET cover (s INSERT team)} in
     active SUBSET larger ==> backups larger SUBSET backups active`,
  REWRITE_TAC[LET_DEF; LET_END_DEF;
    GSYM (REWRITE_RULE[LET_DEF; LET_END_DEF] BF_MF_BACKUP_PLANS)] THEN
  SET_TAC[]);;
