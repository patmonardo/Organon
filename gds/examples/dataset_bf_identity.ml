(* #use "gds/examples/dataset_bf_identity.ml";;
   For one Agent, P is the finite set of paths and f returns the Hub ID.
   The law applies to any finite set and projection. *)
let BF_IMAGE_COUNT = prove
 (`!(f:A->B) (p:A->bool).
      FINITE p ==>
      CARD (IMAGE f p) <= CARD p /\
      (CARD (IMAGE f p) = CARD p <=>
       !x y. x IN p /\ y IN p /\ f x = f y ==> x = y)`,
  SIMP_TAC[CARD_IMAGE_LE; CARD_IMAGE_EQ_INJ]);;
