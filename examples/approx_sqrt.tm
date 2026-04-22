# Computes floor(sqrt(n)) for a unary input n (run of 1s).
#
# Output is unary: k ones means floor(sqrt(n)) = k.
#
# Algorithm — the textbook "sum of the first k odd numbers is k²":
#   n  = 1 + 3 + 5 + … + (2k-1) + remainder, so k = floor(sqrt(n))
# At any moment the tape looks like
#     <1s and x's> | <r s>
# where x's are "1s consumed so far", r's count rounds completed.
#
# After k successful rounds we have consumed k² ones and have k r's.
# To finish round k+1 we need to consume 2k+1 more 1s. We do this by
# visiting each existing r, consuming 2 ones per r, and finally 1 bonus
# one. If any of those consumptions run out of 1s, the machine halts
# accepting with the tape cleaned up to just 1s representing the count.
name: approx_sqrt
description: floor(sqrt(n)) on unary input via successive-odd subtraction.
states: q_init q_at_pipe q_find_r q_consume1 q_consume2 q_return q_bonus q_commit q_seek_pipe q_fail q_convert_r q_halt
input: 1
tape: 1 x | r R _
blank: _
start: q_init
accept: q_halt

# Phase 1 — init: walk past the input ones and drop the '|' separator.
q_init 1 -> q_init 1 R
q_init _ -> q_at_pipe | S

# Phase 2 — start a round: position at '|', step into the r-zone.
q_at_pipe | -> q_find_r | R

# Phase 3 — visit r's left-to-right; each visit consumes 2 ones.
# (Already-visited r's are marked 'R'; after the round they reset.)
q_find_r r -> q_consume1 R L
q_find_r R -> q_find_r R R
q_find_r _ -> q_bonus _ L

# Consume the first of the two ones for the visited r. We may start
# surrounded by other already-marked R's from this round; walk through
# them on the way leftward.
q_consume1 R -> q_consume1 R L
q_consume1 | -> q_consume1 | L
q_consume1 x -> q_consume1 x L
q_consume1 1 -> q_consume2 x L
q_consume1 _ -> q_fail _ R

# Consume the second.
q_consume2 x -> q_consume2 x L
q_consume2 1 -> q_return x R
q_consume2 _ -> q_fail _ R

# Walk back right into the r-zone and pick up the next r.
q_return 1 -> q_return 1 R
q_return x -> q_return x R
q_return | -> q_return | R
q_return R -> q_return R R
q_return r -> q_consume1 R L
q_return _ -> q_bonus _ L

# Bonus one: the "+1" in 2k+1. Walk left through consumed cells to find
# one more unconsumed 1.
q_bonus R -> q_bonus R L
q_bonus | -> q_bonus | L
q_bonus x -> q_bonus x L
q_bonus 1 -> q_commit x R
q_bonus _ -> q_fail _ R

# Commit: round succeeded. Walk right, restore all R → r, and append a
# fresh r at the right end of the r-zone.
q_commit 1 -> q_commit 1 R
q_commit x -> q_commit x R
q_commit | -> q_commit | R
q_commit R -> q_commit r R
q_commit r -> q_commit r R
q_commit _ -> q_seek_pipe r L

# Walk back to '|' to start the next round.
q_seek_pipe r -> q_seek_pipe r L
q_seek_pipe | -> q_find_r | R

# Failure: couldn't consume enough ones. Clean up the tape so that the
# final contents are just the completed-round count in unary.
q_fail x -> q_fail _ R
q_fail | -> q_convert_r _ R

# Any r or R left in the r-zone corresponds to one completed round.
q_convert_r r -> q_convert_r 1 R
q_convert_r R -> q_convert_r 1 R
q_convert_r _ -> q_halt _ S
