# Increments a big-endian binary number by 1.
#
# Input convention: the tape holds a non-empty binary string, most
# significant bit first. "0" increments to "1"; "111" increments to
# "1000" (with the new leading bit written one cell to the left of the
# original input).
name: binary_increment
description: Walk to the right end, then propagate a +1 carry leftward.
states: q_scan q_carry q_halt
input: 0 1
tape: 0 1 _
blank: _
start: q_scan
accept: q_halt

# Walk past every digit to the trailing blank.
q_scan 0 -> q_scan 0 R
q_scan 1 -> q_scan 1 R
q_scan _ -> q_carry _ L

# Now propagate the carry right-to-left:
#   0 + 1 = 1, done.
#   1 + 1 = 10, write 0 and carry left.
#   _ + 1 = 1, overflow past the left end: prepend a new 1.
q_carry 0 -> q_halt 1 S
q_carry 1 -> q_carry 0 L
q_carry _ -> q_halt 1 S
