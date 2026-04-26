# Adds 1 to a unary number (run of 1s).
name: unary_successor
description: Move right past the 1s, write one more 1, halt.
states: q0 q_halt
input: 1
tape: 1 _
blank: _
start: q0
accept: q_halt

q0 1 -> q0 1 R
q0 _ -> q_halt 1 S
