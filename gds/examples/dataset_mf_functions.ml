(* Load in HOL Light with #use "gds/examples/dataset_mf_functions.ml";;
   u is the domain declared by a finite graph in the Kernel. Here the laws
   hold over any u. They concern the maps, independently of execution. *)

let BF_MF_FUNCTION_PLAN = prove
 (`!(f:A->B) (g:B->C) u s.
     IMAGE (g o f) (u INTER s) = IMAGE g (IMAGE f (u INTER s))`,
  REWRITE_TAC[IMAGE_o]);;

(* Pulling a set of Words back to Tokens is relative to the Token domain. *)
let BF_MF_IMAGE_PREIMAGE = prove
 (`!(f:A->B) u s t. s SUBSET u ==>
     (IMAGE f s SUBSET t <=> s SUBSET {x | x IN u /\ f x IN t})`,
  SET_TAC[]);;

(* Exactly which additional occurrences can come back? *)
let BF_MF_EXTRA_WITNESSES = prove
 (`!(f:A->B) u s.
    {x | x IN u /\ f x IN IMAGE f s} DIFF s =
    {x | x IN u /\ ~(x IN s) /\ ?y. y IN s /\ f y = f x}`,
  SET_TAC[]);;
