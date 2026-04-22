# Accepts binary strings that read the same forwards and backwards.
#
# Classic TM palindrome algorithm: read and erase the leftmost symbol,
# walk to the rightmost symbol, check it matches, erase it, walk back
# left, repeat. If at any point the endpoints disagree → reject. If the
# tape becomes empty (even length) or holds a single symbol (odd length)
# → accept.
name: palindrome
description: Decide whether the input over {0,1} is a palindrome.
states: q_start q_right0 q_right1 q_match0 q_match1 q_back q_accept q_reject
input: 0 1
tape: 0 1 _
blank: _
start: q_start
accept: q_accept
reject: q_reject

# q_start: read-and-erase the leftmost symbol, remembering which it was
# by entering a state named after it. Empty tape is trivially a palindrome.
q_start 0 -> q_right0 _ R
q_start 1 -> q_right1 _ R
q_start _ -> q_accept _ S

# q_right0 / q_right1: walk to the right-hand blank, then step left onto
# the rightmost remaining symbol.
q_right0 0 -> q_right0 0 R
q_right0 1 -> q_right0 1 R
q_right0 _ -> q_match0 _ L
q_right1 0 -> q_right1 0 R
q_right1 1 -> q_right1 1 R
q_right1 _ -> q_match1 _ L

# q_matchX: the rightmost symbol must match the one we remembered. If the
# cell is already blank, we had a single character left (odd-length
# palindrome, middle symbol) — accept.
q_match0 0 -> q_back _ L
q_match0 1 -> q_reject 1 S
q_match0 _ -> q_accept _ S
q_match1 1 -> q_back _ L
q_match1 0 -> q_reject 0 S
q_match1 _ -> q_accept _ S

# q_back: walk left back to the leftmost remaining symbol, then restart.
q_back 0 -> q_back 0 L
q_back 1 -> q_back 1 L
q_back _ -> q_start _ R
