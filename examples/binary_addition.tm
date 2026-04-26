# Adds two big-endian binary numbers separated by '#'.
#
# Input convention: `<a>#<b>`, both most-significant-bit first, either
# side possibly empty (empty == 0). On accept, the tape holds the sum
# as a big-endian binary string; leading zeros may be present only when
# both inputs are "0".
#
# Strategy (pedagogical, not fast): while b > 0, decrement b and
# increment a. Each inner loop is just a propagating binary carry or
# borrow, so the whole program stays readable. Once b is all zeros the
# machine erases the separator and the b-digits, leaving the sum in a.
name: binary_addition
description: Repeatedly decrement b and increment a until b reaches 0.
states: q_init q_check_b q_find_b_end q_dec q_back_to_a q_inc q_goto_check q_clean_b q_halt
input: 0 1 #
tape: 0 1 # _
blank: _
start: q_init
accept: q_halt

# q_init: walk right across a to the '#' separator.
q_init 0 -> q_init 0 R
q_init 1 -> q_init 1 R
q_init # -> q_check_b # R

# q_check_b: is b all zeros? Scan right through b.
# If we see a '1', b is non-zero — decrement it.
# If we hit the trailing blank first, b is all zeros — clean up.
q_check_b 0 -> q_check_b 0 R
q_check_b 1 -> q_find_b_end 1 R
q_check_b _ -> q_clean_b _ L

# q_find_b_end: scan to the right end of b.
q_find_b_end 0 -> q_find_b_end 0 R
q_find_b_end 1 -> q_find_b_end 1 R
q_find_b_end _ -> q_dec _ L

# q_dec: binary decrement of the non-zero number b.
# Flip trailing 0s back to 1s (borrow), then flip the first 1 to 0.
q_dec 0 -> q_dec 1 L
q_dec 1 -> q_back_to_a 0 L

# q_back_to_a: walk left through b, across '#', to a's right end.
q_back_to_a 0 -> q_back_to_a 0 L
q_back_to_a 1 -> q_back_to_a 1 L
q_back_to_a # -> q_inc # L

# q_inc: binary increment of a.
# Flip trailing 1s to 0s (carry), then flip the first 0 to 1. If we
# fall off the left end of a, prepend a new leading 1.
q_inc 0 -> q_goto_check 1 R
q_inc 1 -> q_inc 0 L
q_inc _ -> q_goto_check 1 R

# q_goto_check: walk right back to the '#' so we can re-check b.
q_goto_check 0 -> q_goto_check 0 R
q_goto_check 1 -> q_goto_check 1 R
q_goto_check # -> q_check_b # R

# q_clean_b: b is all zeros — erase it and the '#'.
q_clean_b 0 -> q_clean_b _ L
q_clean_b # -> q_halt _ S
