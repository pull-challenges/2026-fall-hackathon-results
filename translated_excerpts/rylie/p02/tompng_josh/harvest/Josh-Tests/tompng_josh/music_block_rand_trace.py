# Trace all random calls in the music block logic

print("""
MUSIC BLOCK RANDOM CALLS (at i=441000, c=0, j_idx=0):

Line 349-353 (branching random):
  if (j_idx as i32 % (m * 4)) < m && !b_flag {
      random_normalized() < 0.5  // 1 call
  } else {
      random_normalized() < 0.2  // 1 call
  }
  Exactly 1 random call, but different value used

Line 354-358 (conditional rand):
  a_note = if a_note < 0 || cond_rand {
      (rand() % 5) as i32  // rand() call
  } else {
      a_note
  }
  Conditional: 0 or 1 random call

Line 359-363 (another random):
  a_note = if random_normalized() < 0.1 {
      (a_note % 5) + 5
  } else {
      a_note
  }
  Exactly 1 random call

Line 365 (another random):
  let b_check = ((H * 40 - c) as f64) < (8.0 * (H as f64) * random_normalized());
  Exactly 1 random call

Line 371, 379 (conditional randoms):
  if condition || ... {
      if b_check {
          O[0] += x_fade * random_normalized();  // 1 call if condition true and b_check true
      } else {
          ... O[idx] += x_fade * random_normalized();  // 1 call if condition true and b_check false and other conditions
      }
  }
  Conditional: 0 or 1 random call

TOTAL GUARANTEED: 4 random calls
CONDITIONAL: 0-2 random calls
TOTAL: 4-6 random calls per music block execution

KEY: The number depends on the values of:
- j_idx % (m*4)
- b_flag
- a_note < 0 || cond_rand
- b_check
- condition
- d_mod

At i=441000:
- j_idx = 0
- m is set at i=0 by: m = 8 + (rand() % 4)
- So m could be 8, 9, 10, 11, or 12

But wait - m is set at EVERY i where (i % (H*60)) == 0!
For X=10: only at i=0
For X=20: at i=0 and i=441000 IS NOT EQUAL TO 0 mod (H*60)!

H*60 = 2,646,000
441000 % 2646000 = 441000 (not 0!)

So the music block at i=441000 uses the SAME m, l, t, u values as were set at i=0!
Since X=10 never reaches i=441000, those values are never re-randomized for X=10.
But for X=20, they are reused.

However, the values should still be the same because the random sequence is the same up to sample 441000...

Unless... OH! I see it now!
""")

# Check when the reset block executes
H = 44100
H_60 = H * 60

print(f"Reset block: if (i % (H*60)) == 0 resets m, l, t, u")
print(f"H*60 = {H_60}")
print(f"\nX=10:")
for i in [0, 100000, 440000, 440999]:
    print(f"  i={i}: i % {H_60} = {i % H_60}, reset? {i % H_60 == 0}")

print(f"\nX=20:")
for i in [0, 100000, 440000, 441000, 500000, 881999]:
    print(f"  i={i}: i % {H_60} = {i % H_60}, reset? {i % H_60 == 0}")

print("\nAH HA! So for both X=10 and X=20, the reset at i=0 sets m, l, t, u")
print("And neither X=10 nor X=20 reaches the next reset at i=2646000")
print("So the same m, l, t, u values are used throughout")
print("\nThen why does the music block at i=441000 (X=20 only) cause divergence 9 samples later?")
