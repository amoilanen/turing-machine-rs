# Multiplies two 2×2 matrices with unary entries.
#
# Input convention (spec §9):
#   a11,a12,a21,a22#b11,b12,b21,b22
# where each entry is a unary tally (a run of 1s, possibly empty for 0).
# Output on accept:
#   c11,c12,c21,c22
# as unary tallies with the same four-cell shape.
#
# Formula: c_ij = a_i1*b_1j + a_i2*b_2j. There are 8 unary products
# total, grouped into 4 pairs (one pair per output cell).
#
# Strategy:
#   1. Relabel each of the eight unary entries to a distinct letter so
#      position-based lookup collapses to symbol-based lookup:
#         A = a11  B = a12  C = a21  D = a22
#         E = b11  F = b12  G = b13  H = b14
#      (clusters stay separated by '.' for readability; '#' becomes '.').
#      Append ';' then '*' — ';' fences input, '*' is the output cursor.
#
#   2. For each output cell c_ij (in order c11, c12, c21, c22):
#         a. pre-relabel: map the four relevant letters to markers
#            (P, Q, S, T) — P pairs with S for product 1, Q pairs with
#            T for product 2.
#         b. run uniform multiplier on (P, S): for each P, walk to each
#            S, append a tally to the active output cell. Restore.
#         c. run uniform multiplier on (Q, T): same shape as (P, S).
#         d. post-relabel: P, Q, S, T → the original letters so later
#            cells still see A..H.
#         e. advance the cursor past the next comma (except after c22).
#
#   3. Finalize: strip everything up to and including ';', and erase
#      the trailing cursor '*'. What remains is the output sequence.
name: matrix_multiplication
description: 2x2 matrix multiplication over unary entries.
states: q_rel_A q_rel_B q_rel_C q_rel_D q_rel_E q_rel_F q_rel_G q_rel_H q_init_star q_back0 q_pre1 q_pre2 q_pre3 q_pre4 q_mul1_outer q_mul1_seek_S q_mul1_append q_mul1_new_star q_mul1_back_to_s q_mul1_restore_s q_mul1_restore_p q_mul2_outer q_mul2_seek_T q_mul2_append q_mul2_new_star q_mul2_back_to_t q_mul2_restore_t q_m2exit_start q_post_count q_post_count_1 q_post_count_2 q_post_count_3 q_post1 q_post2 q_post3 q_post4 q_adv1 q_adv1_b q_adv1_c q_adv2 q_adv2_b q_adv2_c q_adv3 q_adv3_b q_adv3_c q_fin_pre q_fin_out q_halt
input: 1 , #
tape: 1 , # . ; * A B C D E F G H P Q S T p q s t _
blank: _
start: q_rel_A
accept: q_halt

# ==================================================================
# Phase 0 — relabel: convert each unary cluster to a distinct letter.
# A..D are A-matrix entries in row-major order; E..H are B-matrix.
# Commas and '#' become '.' to keep clusters textually distinguishable.
# After relabel, we drop ';' (input/output fence) and '*' (cursor).
# ==================================================================
q_rel_A 1 -> q_rel_A A R
q_rel_A , -> q_rel_B . R

q_rel_B 1 -> q_rel_B B R
q_rel_B , -> q_rel_C . R

q_rel_C 1 -> q_rel_C C R
q_rel_C , -> q_rel_D . R

q_rel_D 1 -> q_rel_D D R
q_rel_D # -> q_rel_E . R

q_rel_E 1 -> q_rel_E E R
q_rel_E , -> q_rel_F . R

q_rel_F 1 -> q_rel_F F R
q_rel_F , -> q_rel_G . R

q_rel_G 1 -> q_rel_G G R
q_rel_G , -> q_rel_H . R

q_rel_H 1 -> q_rel_H H R
q_rel_H _ -> q_init_star ; R

q_init_star _ -> q_back0 * L

# Walk back left to position 0 (first A cluster), then dispatch to
# pre-relabel for cell 1.
q_back0 * -> q_back0 * L
q_back0 ; -> q_back0 ; L
q_back0 A -> q_back0 A L
q_back0 B -> q_back0 B L
q_back0 C -> q_back0 C L
q_back0 D -> q_back0 D L
q_back0 E -> q_back0 E L
q_back0 F -> q_back0 F L
q_back0 G -> q_back0 G L
q_back0 H -> q_back0 H L
q_back0 . -> q_back0 . L
q_back0 _ -> q_pre1 _ R

# ==================================================================
# Cell 1 (c11 = a11*b11 + a12*b21 = A*E + B*G).
#   Pre-relabel: A→P, B→Q, E→S, G→T.
# ==================================================================
q_pre1 A -> q_pre1 P R
q_pre1 B -> q_pre1 Q R
q_pre1 E -> q_pre1 S R
q_pre1 G -> q_pre1 T R
q_pre1 C -> q_pre1 C R
q_pre1 D -> q_pre1 D R
q_pre1 F -> q_pre1 F R
q_pre1 H -> q_pre1 H R
q_pre1 . -> q_pre1 . R
q_pre1 ; -> q_mul1_outer ; L

# ==================================================================
# Cell 2 (c12 = A*F + B*H). Pre-relabel: A→P, B→Q, F→S, H→T.
# ==================================================================
q_pre2 A -> q_pre2 P R
q_pre2 B -> q_pre2 Q R
q_pre2 F -> q_pre2 S R
q_pre2 H -> q_pre2 T R
q_pre2 C -> q_pre2 C R
q_pre2 D -> q_pre2 D R
q_pre2 E -> q_pre2 E R
q_pre2 G -> q_pre2 G R
q_pre2 . -> q_pre2 . R
q_pre2 ; -> q_mul1_outer ; L

# ==================================================================
# Cell 3 (c21 = C*E + D*G). Pre-relabel: C→P, D→Q, E→S, G→T.
# ==================================================================
q_pre3 C -> q_pre3 P R
q_pre3 D -> q_pre3 Q R
q_pre3 E -> q_pre3 S R
q_pre3 G -> q_pre3 T R
q_pre3 A -> q_pre3 A R
q_pre3 B -> q_pre3 B R
q_pre3 F -> q_pre3 F R
q_pre3 H -> q_pre3 H R
q_pre3 . -> q_pre3 . R
q_pre3 ; -> q_mul1_outer ; L

# ==================================================================
# Cell 4 (c22 = C*F + D*H). Pre-relabel: C→P, D→Q, F→S, H→T.
# ==================================================================
q_pre4 C -> q_pre4 P R
q_pre4 D -> q_pre4 Q R
q_pre4 F -> q_pre4 S R
q_pre4 H -> q_pre4 T R
q_pre4 A -> q_pre4 A R
q_pre4 B -> q_pre4 B R
q_pre4 E -> q_pre4 E R
q_pre4 G -> q_pre4 G R
q_pre4 . -> q_pre4 . R
q_pre4 ; -> q_mul1_outer ; L

# ==================================================================
# Uniform multiplier 1 (P × S). For each unmarked P, walk right to an
# unmarked S, append a single '1' to the active output cell (before
# '*'), and restore marks at the end. Starts at ';' going left.
# ==================================================================
q_mul1_outer P -> q_mul1_seek_S p R
q_mul1_outer p -> q_mul1_outer p L
q_mul1_outer S -> q_mul1_outer S L
q_mul1_outer s -> q_mul1_outer s L
q_mul1_outer Q -> q_mul1_outer Q L
q_mul1_outer T -> q_mul1_outer T L
q_mul1_outer A -> q_mul1_outer A L
q_mul1_outer B -> q_mul1_outer B L
q_mul1_outer C -> q_mul1_outer C L
q_mul1_outer D -> q_mul1_outer D L
q_mul1_outer E -> q_mul1_outer E L
q_mul1_outer F -> q_mul1_outer F L
q_mul1_outer G -> q_mul1_outer G L
q_mul1_outer H -> q_mul1_outer H L
q_mul1_outer . -> q_mul1_outer . L
q_mul1_outer _ -> q_mul1_restore_p _ R

q_mul1_seek_S S -> q_mul1_append s R
q_mul1_seek_S s -> q_mul1_seek_S s R
q_mul1_seek_S P -> q_mul1_seek_S P R
q_mul1_seek_S p -> q_mul1_seek_S p R
q_mul1_seek_S Q -> q_mul1_seek_S Q R
q_mul1_seek_S T -> q_mul1_seek_S T R
q_mul1_seek_S A -> q_mul1_seek_S A R
q_mul1_seek_S B -> q_mul1_seek_S B R
q_mul1_seek_S C -> q_mul1_seek_S C R
q_mul1_seek_S D -> q_mul1_seek_S D R
q_mul1_seek_S E -> q_mul1_seek_S E R
q_mul1_seek_S F -> q_mul1_seek_S F R
q_mul1_seek_S G -> q_mul1_seek_S G R
q_mul1_seek_S H -> q_mul1_seek_S H R
q_mul1_seek_S . -> q_mul1_seek_S . R
q_mul1_seek_S ; -> q_mul1_restore_s ; L

# q_mul1_append walks right from the just-marked 's' through the rest of
# the input region (letters, '.', ';') and the output region (1s, commas)
# to the cursor '*'.
q_mul1_append s -> q_mul1_append s R
q_mul1_append S -> q_mul1_append S R
q_mul1_append P -> q_mul1_append P R
q_mul1_append p -> q_mul1_append p R
q_mul1_append Q -> q_mul1_append Q R
q_mul1_append T -> q_mul1_append T R
q_mul1_append A -> q_mul1_append A R
q_mul1_append B -> q_mul1_append B R
q_mul1_append C -> q_mul1_append C R
q_mul1_append D -> q_mul1_append D R
q_mul1_append E -> q_mul1_append E R
q_mul1_append F -> q_mul1_append F R
q_mul1_append G -> q_mul1_append G R
q_mul1_append H -> q_mul1_append H R
q_mul1_append . -> q_mul1_append . R
q_mul1_append 1 -> q_mul1_append 1 R
q_mul1_append , -> q_mul1_append , R
q_mul1_append ; -> q_mul1_append ; R
q_mul1_append * -> q_mul1_new_star 1 R

q_mul1_new_star _ -> q_mul1_back_to_s * L

q_mul1_back_to_s 1 -> q_mul1_back_to_s 1 L
q_mul1_back_to_s , -> q_mul1_back_to_s , L
q_mul1_back_to_s * -> q_mul1_back_to_s * L
q_mul1_back_to_s ; -> q_mul1_back_to_s ; L
q_mul1_back_to_s P -> q_mul1_back_to_s P L
q_mul1_back_to_s p -> q_mul1_back_to_s p L
q_mul1_back_to_s Q -> q_mul1_back_to_s Q L
q_mul1_back_to_s T -> q_mul1_back_to_s T L
q_mul1_back_to_s S -> q_mul1_back_to_s S L
q_mul1_back_to_s A -> q_mul1_back_to_s A L
q_mul1_back_to_s B -> q_mul1_back_to_s B L
q_mul1_back_to_s C -> q_mul1_back_to_s C L
q_mul1_back_to_s D -> q_mul1_back_to_s D L
q_mul1_back_to_s E -> q_mul1_back_to_s E L
q_mul1_back_to_s F -> q_mul1_back_to_s F L
q_mul1_back_to_s G -> q_mul1_back_to_s G L
q_mul1_back_to_s H -> q_mul1_back_to_s H L
q_mul1_back_to_s . -> q_mul1_back_to_s . L
q_mul1_back_to_s s -> q_mul1_seek_S s R

# Inner exhausted: walk left restoring s → S. Any other tape symbol
# (dots, letters, other markers) is passed through. Stop at 'p' — the
# marked-P cell whose row we just finished pairing — then hand control
# back to the outer loop positioned just left of it.
q_mul1_restore_s s -> q_mul1_restore_s S L
q_mul1_restore_s S -> q_mul1_restore_s S L
q_mul1_restore_s . -> q_mul1_restore_s . L
q_mul1_restore_s A -> q_mul1_restore_s A L
q_mul1_restore_s B -> q_mul1_restore_s B L
q_mul1_restore_s C -> q_mul1_restore_s C L
q_mul1_restore_s D -> q_mul1_restore_s D L
q_mul1_restore_s E -> q_mul1_restore_s E L
q_mul1_restore_s F -> q_mul1_restore_s F L
q_mul1_restore_s G -> q_mul1_restore_s G L
q_mul1_restore_s H -> q_mul1_restore_s H L
q_mul1_restore_s P -> q_mul1_restore_s P L
q_mul1_restore_s Q -> q_mul1_restore_s Q L
q_mul1_restore_s T -> q_mul1_restore_s T L
q_mul1_restore_s p -> q_mul1_outer p L

# Outer exhausted: walk right restoring p → P, and hand off to mul2.
q_mul1_restore_p p -> q_mul1_restore_p P R
q_mul1_restore_p P -> q_mul1_restore_p P R
q_mul1_restore_p S -> q_mul1_restore_p S R
q_mul1_restore_p Q -> q_mul1_restore_p Q R
q_mul1_restore_p T -> q_mul1_restore_p T R
q_mul1_restore_p A -> q_mul1_restore_p A R
q_mul1_restore_p B -> q_mul1_restore_p B R
q_mul1_restore_p C -> q_mul1_restore_p C R
q_mul1_restore_p D -> q_mul1_restore_p D R
q_mul1_restore_p E -> q_mul1_restore_p E R
q_mul1_restore_p F -> q_mul1_restore_p F R
q_mul1_restore_p G -> q_mul1_restore_p G R
q_mul1_restore_p H -> q_mul1_restore_p H R
q_mul1_restore_p . -> q_mul1_restore_p . R
q_mul1_restore_p ; -> q_mul2_outer ; L

# ==================================================================
# Uniform multiplier 2 (Q × T). Same shape as mul1, different letter pair.
# Exit from restore_q picks up one of four per-cell "q_m2exit_K" states.
# ==================================================================
q_mul2_outer Q -> q_mul2_seek_T q R
q_mul2_outer q -> q_mul2_outer q L
q_mul2_outer T -> q_mul2_outer T L
q_mul2_outer t -> q_mul2_outer t L
q_mul2_outer P -> q_mul2_outer P L
q_mul2_outer S -> q_mul2_outer S L
q_mul2_outer A -> q_mul2_outer A L
q_mul2_outer B -> q_mul2_outer B L
q_mul2_outer C -> q_mul2_outer C L
q_mul2_outer D -> q_mul2_outer D L
q_mul2_outer E -> q_mul2_outer E L
q_mul2_outer F -> q_mul2_outer F L
q_mul2_outer G -> q_mul2_outer G L
q_mul2_outer H -> q_mul2_outer H L
q_mul2_outer . -> q_mul2_outer . L
q_mul2_outer _ -> q_m2exit_start _ R

q_mul2_seek_T T -> q_mul2_append t R
q_mul2_seek_T t -> q_mul2_seek_T t R
q_mul2_seek_T Q -> q_mul2_seek_T Q R
q_mul2_seek_T q -> q_mul2_seek_T q R
q_mul2_seek_T P -> q_mul2_seek_T P R
q_mul2_seek_T S -> q_mul2_seek_T S R
q_mul2_seek_T A -> q_mul2_seek_T A R
q_mul2_seek_T B -> q_mul2_seek_T B R
q_mul2_seek_T C -> q_mul2_seek_T C R
q_mul2_seek_T D -> q_mul2_seek_T D R
q_mul2_seek_T E -> q_mul2_seek_T E R
q_mul2_seek_T F -> q_mul2_seek_T F R
q_mul2_seek_T G -> q_mul2_seek_T G R
q_mul2_seek_T H -> q_mul2_seek_T H R
q_mul2_seek_T . -> q_mul2_seek_T . R
q_mul2_seek_T ; -> q_mul2_restore_t ; L

q_mul2_append t -> q_mul2_append t R
q_mul2_append T -> q_mul2_append T R
q_mul2_append Q -> q_mul2_append Q R
q_mul2_append q -> q_mul2_append q R
q_mul2_append P -> q_mul2_append P R
q_mul2_append S -> q_mul2_append S R
q_mul2_append A -> q_mul2_append A R
q_mul2_append B -> q_mul2_append B R
q_mul2_append C -> q_mul2_append C R
q_mul2_append D -> q_mul2_append D R
q_mul2_append E -> q_mul2_append E R
q_mul2_append F -> q_mul2_append F R
q_mul2_append G -> q_mul2_append G R
q_mul2_append H -> q_mul2_append H R
q_mul2_append . -> q_mul2_append . R
q_mul2_append 1 -> q_mul2_append 1 R
q_mul2_append , -> q_mul2_append , R
q_mul2_append ; -> q_mul2_append ; R
q_mul2_append * -> q_mul2_new_star 1 R

q_mul2_new_star _ -> q_mul2_back_to_t * L

q_mul2_back_to_t 1 -> q_mul2_back_to_t 1 L
q_mul2_back_to_t , -> q_mul2_back_to_t , L
q_mul2_back_to_t * -> q_mul2_back_to_t * L
q_mul2_back_to_t ; -> q_mul2_back_to_t ; L
q_mul2_back_to_t Q -> q_mul2_back_to_t Q L
q_mul2_back_to_t q -> q_mul2_back_to_t q L
q_mul2_back_to_t P -> q_mul2_back_to_t P L
q_mul2_back_to_t S -> q_mul2_back_to_t S L
q_mul2_back_to_t T -> q_mul2_back_to_t T L
q_mul2_back_to_t A -> q_mul2_back_to_t A L
q_mul2_back_to_t B -> q_mul2_back_to_t B L
q_mul2_back_to_t C -> q_mul2_back_to_t C L
q_mul2_back_to_t D -> q_mul2_back_to_t D L
q_mul2_back_to_t E -> q_mul2_back_to_t E L
q_mul2_back_to_t F -> q_mul2_back_to_t F L
q_mul2_back_to_t G -> q_mul2_back_to_t G L
q_mul2_back_to_t H -> q_mul2_back_to_t H L
q_mul2_back_to_t . -> q_mul2_back_to_t . L
q_mul2_back_to_t t -> q_mul2_seek_T t R

q_mul2_restore_t t -> q_mul2_restore_t T L
q_mul2_restore_t T -> q_mul2_restore_t T L
q_mul2_restore_t . -> q_mul2_restore_t . L
q_mul2_restore_t A -> q_mul2_restore_t A L
q_mul2_restore_t B -> q_mul2_restore_t B L
q_mul2_restore_t C -> q_mul2_restore_t C L
q_mul2_restore_t D -> q_mul2_restore_t D L
q_mul2_restore_t E -> q_mul2_restore_t E L
q_mul2_restore_t F -> q_mul2_restore_t F L
q_mul2_restore_t G -> q_mul2_restore_t G L
q_mul2_restore_t H -> q_mul2_restore_t H L
q_mul2_restore_t P -> q_mul2_restore_t P L
q_mul2_restore_t S -> q_mul2_restore_t S L
q_mul2_restore_t Q -> q_mul2_restore_t Q L
q_mul2_restore_t q -> q_mul2_outer q L

# ==================================================================
# mul2 exit: q_m2exit_start walks right from the left blank, restoring
# q → Q. We land at the cell-specific dispatcher depending on which
# cell we're processing — we track that via one of the four K_* markers
# we'll deposit on the tape during cursor advance.
# ==================================================================
q_m2exit_start q -> q_m2exit_start Q R
q_m2exit_start Q -> q_m2exit_start Q R
q_m2exit_start A -> q_m2exit_start A R
q_m2exit_start B -> q_m2exit_start B R
q_m2exit_start C -> q_m2exit_start C R
q_m2exit_start D -> q_m2exit_start D R
q_m2exit_start E -> q_m2exit_start E R
q_m2exit_start F -> q_m2exit_start F R
q_m2exit_start G -> q_m2exit_start G R
q_m2exit_start H -> q_m2exit_start H R
q_m2exit_start P -> q_m2exit_start P R
q_m2exit_start S -> q_m2exit_start S R
q_m2exit_start T -> q_m2exit_start T R
q_m2exit_start . -> q_m2exit_start . R
q_m2exit_start ; -> q_post_count ; R

# Count commas in the output region (between ';' and '*') to decide
# which cell just completed. 0 commas → cell 1 (→ q_post1); 1 → post2;
# 2 → post3; 3 → post4. Enter at the position right after ';'.
q_post_count 1 -> q_post_count 1 R
q_post_count * -> q_post1 * L
q_post_count , -> q_post_count_1 , R

q_post_count_1 1 -> q_post_count_1 1 R
q_post_count_1 * -> q_post2 * L
q_post_count_1 , -> q_post_count_2 , R

q_post_count_2 1 -> q_post_count_2 1 R
q_post_count_2 * -> q_post3 * L
q_post_count_2 , -> q_post_count_3 , R

q_post_count_3 1 -> q_post_count_3 1 R
q_post_count_3 * -> q_post4 * L

# ==================================================================
# Post-relabel per cell: walk left from '*' through the letters to the
# left blank, mapping markers back to original letters.
#   Cell 1: P→A, Q→B, S→E, T→G.
#   Cell 2: P→A, Q→B, S→F, T→H.
#   Cell 3: P→C, Q→D, S→E, T→G.
#   Cell 4: P→C, Q→D, S→F, T→H.
# ==================================================================
q_post1 P -> q_post1 A L
q_post1 Q -> q_post1 B L
q_post1 S -> q_post1 E L
q_post1 T -> q_post1 G L
q_post1 1 -> q_post1 1 L
q_post1 , -> q_post1 , L
q_post1 * -> q_post1 * L
q_post1 ; -> q_post1 ; L
q_post1 A -> q_post1 A L
q_post1 B -> q_post1 B L
q_post1 C -> q_post1 C L
q_post1 D -> q_post1 D L
q_post1 E -> q_post1 E L
q_post1 F -> q_post1 F L
q_post1 G -> q_post1 G L
q_post1 H -> q_post1 H L
q_post1 . -> q_post1 . L
q_post1 _ -> q_adv1 _ R

q_post2 P -> q_post2 A L
q_post2 Q -> q_post2 B L
q_post2 S -> q_post2 F L
q_post2 T -> q_post2 H L
q_post2 1 -> q_post2 1 L
q_post2 , -> q_post2 , L
q_post2 * -> q_post2 * L
q_post2 ; -> q_post2 ; L
q_post2 A -> q_post2 A L
q_post2 B -> q_post2 B L
q_post2 C -> q_post2 C L
q_post2 D -> q_post2 D L
q_post2 E -> q_post2 E L
q_post2 F -> q_post2 F L
q_post2 G -> q_post2 G L
q_post2 H -> q_post2 H L
q_post2 . -> q_post2 . L
q_post2 _ -> q_adv2 _ R

q_post3 P -> q_post3 C L
q_post3 Q -> q_post3 D L
q_post3 S -> q_post3 E L
q_post3 T -> q_post3 G L
q_post3 1 -> q_post3 1 L
q_post3 , -> q_post3 , L
q_post3 * -> q_post3 * L
q_post3 ; -> q_post3 ; L
q_post3 A -> q_post3 A L
q_post3 B -> q_post3 B L
q_post3 C -> q_post3 C L
q_post3 D -> q_post3 D L
q_post3 E -> q_post3 E L
q_post3 F -> q_post3 F L
q_post3 G -> q_post3 G L
q_post3 H -> q_post3 H L
q_post3 . -> q_post3 . L
q_post3 _ -> q_adv3 _ R

q_post4 P -> q_post4 C L
q_post4 Q -> q_post4 D L
q_post4 S -> q_post4 F L
q_post4 T -> q_post4 H L
q_post4 1 -> q_post4 1 L
q_post4 , -> q_post4 , L
q_post4 * -> q_post4 * L
q_post4 ; -> q_post4 ; L
q_post4 A -> q_post4 A L
q_post4 B -> q_post4 B L
q_post4 C -> q_post4 C L
q_post4 D -> q_post4 D L
q_post4 E -> q_post4 E L
q_post4 F -> q_post4 F L
q_post4 G -> q_post4 G L
q_post4 H -> q_post4 H L
q_post4 . -> q_post4 . L
q_post4 _ -> q_fin_pre _ R

# ==================================================================
# Advance cursor: turn the current '*' into ',', and place a new '*'
# at the next blank. Then walk back to position 0 and dispatch to the
# next cell's pre-relabel state.
# ==================================================================
q_adv1 1 -> q_adv1 1 R
q_adv1 , -> q_adv1 , R
q_adv1 ; -> q_adv1 ; R
q_adv1 A -> q_adv1 A R
q_adv1 B -> q_adv1 B R
q_adv1 C -> q_adv1 C R
q_adv1 D -> q_adv1 D R
q_adv1 E -> q_adv1 E R
q_adv1 F -> q_adv1 F R
q_adv1 G -> q_adv1 G R
q_adv1 H -> q_adv1 H R
q_adv1 . -> q_adv1 . R
q_adv1 * -> q_adv1_b , R
q_adv1_b _ -> q_adv1_c * L
q_adv1_c 1 -> q_adv1_c 1 L
q_adv1_c , -> q_adv1_c , L
q_adv1_c * -> q_adv1_c * L
q_adv1_c ; -> q_adv1_c ; L
q_adv1_c A -> q_adv1_c A L
q_adv1_c B -> q_adv1_c B L
q_adv1_c C -> q_adv1_c C L
q_adv1_c D -> q_adv1_c D L
q_adv1_c E -> q_adv1_c E L
q_adv1_c F -> q_adv1_c F L
q_adv1_c G -> q_adv1_c G L
q_adv1_c H -> q_adv1_c H L
q_adv1_c . -> q_adv1_c . L
q_adv1_c _ -> q_pre2 _ R

q_adv2 1 -> q_adv2 1 R
q_adv2 , -> q_adv2 , R
q_adv2 ; -> q_adv2 ; R
q_adv2 A -> q_adv2 A R
q_adv2 B -> q_adv2 B R
q_adv2 C -> q_adv2 C R
q_adv2 D -> q_adv2 D R
q_adv2 E -> q_adv2 E R
q_adv2 F -> q_adv2 F R
q_adv2 G -> q_adv2 G R
q_adv2 H -> q_adv2 H R
q_adv2 . -> q_adv2 . R
q_adv2 * -> q_adv2_b , R
q_adv2_b _ -> q_adv2_c * L
q_adv2_c 1 -> q_adv2_c 1 L
q_adv2_c , -> q_adv2_c , L
q_adv2_c * -> q_adv2_c * L
q_adv2_c ; -> q_adv2_c ; L
q_adv2_c A -> q_adv2_c A L
q_adv2_c B -> q_adv2_c B L
q_adv2_c C -> q_adv2_c C L
q_adv2_c D -> q_adv2_c D L
q_adv2_c E -> q_adv2_c E L
q_adv2_c F -> q_adv2_c F L
q_adv2_c G -> q_adv2_c G L
q_adv2_c H -> q_adv2_c H L
q_adv2_c . -> q_adv2_c . L
q_adv2_c _ -> q_pre3 _ R

q_adv3 1 -> q_adv3 1 R
q_adv3 , -> q_adv3 , R
q_adv3 ; -> q_adv3 ; R
q_adv3 A -> q_adv3 A R
q_adv3 B -> q_adv3 B R
q_adv3 C -> q_adv3 C R
q_adv3 D -> q_adv3 D R
q_adv3 E -> q_adv3 E R
q_adv3 F -> q_adv3 F R
q_adv3 G -> q_adv3 G R
q_adv3 H -> q_adv3 H R
q_adv3 . -> q_adv3 . R
q_adv3 * -> q_adv3_b , R
q_adv3_b _ -> q_adv3_c * L
q_adv3_c 1 -> q_adv3_c 1 L
q_adv3_c , -> q_adv3_c , L
q_adv3_c * -> q_adv3_c * L
q_adv3_c ; -> q_adv3_c ; L
q_adv3_c A -> q_adv3_c A L
q_adv3_c B -> q_adv3_c B L
q_adv3_c C -> q_adv3_c C L
q_adv3_c D -> q_adv3_c D L
q_adv3_c E -> q_adv3_c E L
q_adv3_c F -> q_adv3_c F L
q_adv3_c G -> q_adv3_c G L
q_adv3_c H -> q_adv3_c H L
q_adv3_c . -> q_adv3_c . L
q_adv3_c _ -> q_pre4 _ R

# ==================================================================
# Finalize: erase everything up to and including ';', then walk across
# the output and erase the trailing '*'. What remains (between what
# used to be ';' and what used to be '*') is the four-cell unary
# output we want.
# ==================================================================
q_fin_pre A -> q_fin_pre _ R
q_fin_pre B -> q_fin_pre _ R
q_fin_pre C -> q_fin_pre _ R
q_fin_pre D -> q_fin_pre _ R
q_fin_pre E -> q_fin_pre _ R
q_fin_pre F -> q_fin_pre _ R
q_fin_pre G -> q_fin_pre _ R
q_fin_pre H -> q_fin_pre _ R
q_fin_pre . -> q_fin_pre _ R
q_fin_pre ; -> q_fin_out _ R

q_fin_out 1 -> q_fin_out 1 R
q_fin_out , -> q_fin_out , R
q_fin_out * -> q_halt _ S
