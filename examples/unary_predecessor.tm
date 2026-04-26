# Subtracts 1 from a unary number (run of 1s).
#
# Input convention: n ones for the number n, n >= 1. An empty input
# represents 0, whose predecessor is undefined; the machine rejects in
# that case (head walks past the input and finds no 1 to erase).
name: unary_predecessor
description: Scan to the end, move one cell back, erase the last 1, halt.
states: q_scan q_back q_halt
input: 1
tape: 1 _
blank: _
start: q_scan
accept: q_halt

# Walk right past every 1 until the trailing blank.
q_scan 1 -> q_scan 1 R
q_scan _ -> q_back _ L

# Last cell of input: erase the 1 and halt. If there was no 1 (empty
# input), q_back has no transition on '_' and the machine rejects.
q_back 1 -> q_halt _ S
