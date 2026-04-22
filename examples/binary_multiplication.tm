# Multiplies two big-endian binary numbers separated by '#'.
#
# Input convention: `<a>#<b>`, both MSB-first, non-empty. On accept the
# tape holds `a * b` as a big-endian binary string (with a leading zero
# only when the result is zero).
#
# Strategy (pedagogical, not fast): repeated addition.
#   while b > 0: acc += a; b--
# The accumulator grows LEFTWARD into the blank region past position 0,
# so it has unbounded room to extend without shifting any separators.
#
# Tape layout during execution:
#   <acc>|<a>#<b>$<scratch>
# where '|' is the right boundary of the accumulator, '$' marks the
# boundary between b and scratch, and `scratch` is a destructively-
# consumed copy of `a` used by each addition pass.
#
# Inner operations:
#   1. copy a → scratch  (mark bits of a as Z/O while mirroring to end
#      of tape; then restore Z→0, O→1)
#   2. add scratch → acc (decrement scratch by 1, increment acc by 1,
#      loop until scratch is zero)
#
# The scratch region may accumulate harmless leading zeros across
# rounds — those are leftovers from previous addition passes and do
# not affect the value being added.
name: binary_multiplication
description: Multiply two binary numbers via repeated addition with copy-and-add rounds.
states: q_init q_init_pass_b q_seek_left q_loop q_check_b q_found_b_one q_dec_b q_after_dec_b q_goto_a_start q_copy_find q_copy_send_0 q_copy_send_1 q_copy_return q_copy_restore q_add_goto_scratch q_add_check_scratch q_add_find_end_sc q_add_dec_sc q_add_back_to_acc q_add_cross_to_a q_add_inc_acc q_add_return_to_sc q_add_done q_add_done_cross q_fin_scratch q_fin_back q_fin_check_acc q_halt_zero q_halt
input: 0 1 #
tape: 0 1 # | $ Z O _
blank: _
start: q_init
accept: q_halt

# ------------------------------------------------------------------
# Phase 1 — init: walk to the right end of b, drop '$' as the scratch
# boundary, then walk back to position -1 and drop '|'. Head ends at
# position 0, ready to enter the main loop.
# ------------------------------------------------------------------
q_init 0 -> q_init 0 R
q_init 1 -> q_init 1 R
q_init # -> q_init_pass_b # R
q_init_pass_b 0 -> q_init_pass_b 0 R
q_init_pass_b 1 -> q_init_pass_b 1 R
q_init_pass_b _ -> q_seek_left $ L

q_seek_left 0 -> q_seek_left 0 L
q_seek_left 1 -> q_seek_left 1 L
q_seek_left # -> q_seek_left # L
q_seek_left _ -> q_loop | R

# ------------------------------------------------------------------
# Phase 2 — main loop: from position 0, skim to '#', then scan b.
# ------------------------------------------------------------------
q_loop | -> q_loop | R
q_loop 0 -> q_loop 0 R
q_loop 1 -> q_loop 1 R
q_loop # -> q_check_b # R

# Scan b left-to-right: if we find a '1', b is non-zero. If we reach
# '$' having seen only '0's (or an empty b), b is zero → done.
q_check_b 0 -> q_check_b 0 R
q_check_b 1 -> q_found_b_one 1 R
q_check_b $ -> q_fin_scratch $ R

# Walk to the right end of b (the '$'), then step left onto the LSB
# for decrement.
q_found_b_one 0 -> q_found_b_one 0 R
q_found_b_one 1 -> q_found_b_one 1 R
q_found_b_one $ -> q_dec_b $ L

# ------------------------------------------------------------------
# Phase 3 — binary decrement of b: flip trailing 0s to 1s (borrow),
# then flip the first 1 to 0. b is known non-zero here.
# ------------------------------------------------------------------
q_dec_b 0 -> q_dec_b 1 L
q_dec_b 1 -> q_after_dec_b 0 L

q_after_dec_b 0 -> q_after_dec_b 0 L
q_after_dec_b 1 -> q_after_dec_b 1 L
q_after_dec_b # -> q_goto_a_start # L

q_goto_a_start 0 -> q_goto_a_start 0 L
q_goto_a_start 1 -> q_goto_a_start 1 L
q_goto_a_start | -> q_copy_find | R

# ------------------------------------------------------------------
# Phase 4 — copy a → scratch (non-destructive).
# Iterate: find the leftmost unmarked bit in a, mark it (0→Z, 1→O),
# carry the same bit to the tape's right end (appending to scratch).
# When all a bits are marked, walk back left and restore Z→0, O→1.
# ------------------------------------------------------------------
q_copy_find Z -> q_copy_find Z R
q_copy_find O -> q_copy_find O R
q_copy_find 0 -> q_copy_send_0 Z R
q_copy_find 1 -> q_copy_send_1 O R
q_copy_find # -> q_copy_restore # L

q_copy_send_0 0 -> q_copy_send_0 0 R
q_copy_send_0 1 -> q_copy_send_0 1 R
q_copy_send_0 Z -> q_copy_send_0 Z R
q_copy_send_0 O -> q_copy_send_0 O R
q_copy_send_0 # -> q_copy_send_0 # R
q_copy_send_0 $ -> q_copy_send_0 $ R
q_copy_send_0 _ -> q_copy_return 0 L

q_copy_send_1 0 -> q_copy_send_1 0 R
q_copy_send_1 1 -> q_copy_send_1 1 R
q_copy_send_1 Z -> q_copy_send_1 Z R
q_copy_send_1 O -> q_copy_send_1 O R
q_copy_send_1 # -> q_copy_send_1 # R
q_copy_send_1 $ -> q_copy_send_1 $ R
q_copy_send_1 _ -> q_copy_return 1 L

q_copy_return 0 -> q_copy_return 0 L
q_copy_return 1 -> q_copy_return 1 L
q_copy_return Z -> q_copy_return Z L
q_copy_return O -> q_copy_return O L
q_copy_return $ -> q_copy_return $ L
q_copy_return # -> q_copy_return # L
q_copy_return | -> q_copy_find | R

q_copy_restore 0 -> q_copy_restore 0 L
q_copy_restore 1 -> q_copy_restore 1 L
q_copy_restore Z -> q_copy_restore 0 L
q_copy_restore O -> q_copy_restore 1 L
q_copy_restore | -> q_add_goto_scratch | R

# ------------------------------------------------------------------
# Phase 5 — add scratch → acc, destructively consuming scratch.
# While scratch has any 1: dec scratch, inc acc.
# ------------------------------------------------------------------
q_add_goto_scratch 0 -> q_add_goto_scratch 0 R
q_add_goto_scratch 1 -> q_add_goto_scratch 1 R
q_add_goto_scratch # -> q_add_goto_scratch # R
q_add_goto_scratch $ -> q_add_check_scratch $ R

q_add_check_scratch 0 -> q_add_check_scratch 0 R
q_add_check_scratch 1 -> q_add_find_end_sc 1 R
q_add_check_scratch _ -> q_add_done _ L

q_add_find_end_sc 0 -> q_add_find_end_sc 0 R
q_add_find_end_sc 1 -> q_add_find_end_sc 1 R
q_add_find_end_sc _ -> q_add_dec_sc _ L

# Binary decrement of scratch (non-zero): borrow through trailing 0s.
q_add_dec_sc 0 -> q_add_dec_sc 1 L
q_add_dec_sc 1 -> q_add_back_to_acc 0 L

# Walk left across any remaining scratch and through b/#/a to '|'.
q_add_back_to_acc 0 -> q_add_back_to_acc 0 L
q_add_back_to_acc 1 -> q_add_back_to_acc 1 L
q_add_back_to_acc $ -> q_add_cross_to_a $ L

q_add_cross_to_a 0 -> q_add_cross_to_a 0 L
q_add_cross_to_a 1 -> q_add_cross_to_a 1 L
q_add_cross_to_a # -> q_add_cross_to_a # L
q_add_cross_to_a | -> q_add_inc_acc | L

# Binary increment of acc. Acc is MSB-first with LSB closest to '|',
# so incrementing means flipping trailing 1s (rightmost-first) to 0s
# and then a single 0 to 1. If we reach the far-left blank the acc was
# all 1s (or empty) and we simply write a new leading 1.
q_add_inc_acc 0 -> q_add_return_to_sc 1 R
q_add_inc_acc 1 -> q_add_inc_acc 0 L
q_add_inc_acc _ -> q_add_return_to_sc 1 R

q_add_return_to_sc 0 -> q_add_return_to_sc 0 R
q_add_return_to_sc 1 -> q_add_return_to_sc 1 R
q_add_return_to_sc | -> q_add_goto_scratch | R

# Scratch hit zero → this add-round is complete. Walk back to '|' and
# restart the outer loop to re-check b.
q_add_done 0 -> q_add_done 0 L
q_add_done 1 -> q_add_done 1 L
q_add_done $ -> q_add_done_cross $ L

q_add_done_cross 0 -> q_add_done_cross 0 L
q_add_done_cross 1 -> q_add_done_cross 1 L
q_add_done_cross # -> q_add_done_cross # L
q_add_done_cross | -> q_loop | R

# ------------------------------------------------------------------
# Phase 6 — finalize: b is zero. Clean scratch, then erase a/#/b/$/|
# leftward, leaving the accumulator alone. If acc is empty we write a
# single '0' so that "0 * x" prints as "0" rather than blank.
# ------------------------------------------------------------------
q_fin_scratch 0 -> q_fin_scratch _ R
q_fin_scratch 1 -> q_fin_scratch _ R
q_fin_scratch _ -> q_fin_back _ L

q_fin_back _ -> q_fin_back _ L
q_fin_back $ -> q_fin_back _ L
q_fin_back 0 -> q_fin_back _ L
q_fin_back 1 -> q_fin_back _ L
q_fin_back # -> q_fin_back _ L
q_fin_back | -> q_fin_check_acc _ L

q_fin_check_acc _ -> q_halt_zero _ R
q_fin_check_acc 0 -> q_halt 0 S
q_fin_check_acc 1 -> q_halt 1 S

q_halt_zero _ -> q_halt 0 S
