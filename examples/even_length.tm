# Accepts strings over {0,1} of even length; rejects odd-length ones.
#
# This is a classic finite-state decision, but dressed up as a Turing
# machine so students can see that a TM trivially subsumes a DFA: the
# tape is never rewritten and the head only moves right.
name: even_length
description: Alternate between "even so far" and "odd so far", then check where we land.
states: q_even q_odd q_accept q_reject
input: 0 1
tape: 0 1 _
blank: _
start: q_even
accept: q_accept
reject: q_reject

# Each symbol flips the parity bit.
q_even 0 -> q_odd 0 R
q_even 1 -> q_odd 1 R
q_odd 0 -> q_even 0 R
q_odd 1 -> q_even 1 R

# At end of input, commit to the current parity.
q_even _ -> q_accept _ S
q_odd _ -> q_reject _ S
