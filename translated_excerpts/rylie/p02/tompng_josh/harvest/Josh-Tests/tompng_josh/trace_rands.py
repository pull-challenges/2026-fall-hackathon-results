# Analyze the main loop to understand random call structure

# Looking at lines 289-414 of src/main.rs, the main loop:
# for i in 0..(X as usize) {
#   for k in (0..3).rev() {  // 3 iterations
#     rand() % P (line 292)
#     random_normalized() (line 294)
#     ===== Inner loop: 1 or 3 random calls depending on branching
#   }
#   random_normalized() (line 311)
#   random_normalized() (line 312)
#   random_normalized() (line 316)  // in f_func
#   for k in (0..4).rev() {  // 4 iterations
#     random_normalized() (line 320)  // in f_func
#   }
#   if (i % (H*60)) == 0 {  // This is the problem!
#     rand() % 4 (line 324)
#     rand() % 4 (line 325)
#     more rands inside...
#   }
#   ... rest of loop

# The key is: if (i % (H*60)) == 0 is condition-based!
# H = 44100, so H*60 = 2646000

H = 44100
H_60 = H * 60

print(f"H*60 = {H_60}")
print(f"This block executes at iterations: 0, {H_60}, {2*H_60}, ...")

x10_iters = 10 * H
x20_iters = 20 * H

print(f"\nX=10 iterations: 0 to {x10_iters-1}")
print(f"X=20 iterations: 0 to {x20_iters-1}")

print(f"\nH*60 blocks in X=10: iteration 0")
print(f"H*60 blocks in X=20: iterations 0")
print("This block triggers at the same time, so both X=10 and X=20 execute it the same way in the first 10 seconds.")

# But wait, is there a different problem?
# Let me look at lines 319-329 more carefully

print("\n\nActually, let me check if there's an off-by-one in how random numbers are consumed...")
print("Or if the first divergence sample at 441009 (9 past X=10 boundary) suggests...")
print("that the random number sequence has accumulated differently by that point.")

# The fact that it diverges exactly 9 samples (0.0002 seconds) later is suspicious
# This could indicate floating-point accumulation error

print("\n\nHypothesis: The random sequence is identical, but floating-point rounding")
print("in the state variables (Q, S, T, etc.) causes different truncation at sample boundaries")
