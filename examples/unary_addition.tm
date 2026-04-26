# Adds two unary numbers separated by '#'.
#
# Input convention: `<a>#<b>`, where each of a, b is a run of 1s
# (possibly empty). On accept, the tape holds `a+b` ones.
#
# Trick: replace the '#' separator with a '1', giving `a` followed by
# `b+1` ones. Then erase one 1 from the right-hand end to compensate.
name: unary_addition
description: Bridge the '#' separator with a 1, then erase the last 1.
states: q_find q_tail q_back q_halt
input: 1 #
tape: 1 # _
blank: _
start: q_find
accept: q_halt

# Scan through a until we reach the '#'.
q_find 1 -> q_find 1 R
q_find # -> q_tail 1 R

# Now scan through b until we reach the trailing blank.
q_tail 1 -> q_tail 1 R
q_tail _ -> q_back _ L

# Erase the rightmost 1 (which may be the '1' we just wrote if b was
# empty — that's fine, it still leaves exactly a+b ones on the tape).
q_back 1 -> q_halt _ S
