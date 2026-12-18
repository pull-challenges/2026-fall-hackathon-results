#include <stdio.h>

int main() {
    int H = 44100;
    
    printf("Random number calls per main loop iteration:\n\n");
    printf("Lines 290-309 (for k in 0..3):\n");
    printf("  - Line 292: rand() %% P (3 times, once per k)\n");
    printf("  - Line 294: random_normalized() (3 times, once per k)\n");
    printf("  Total: 6 rands per iteration\n\n");
    
    printf("Lines 311-314:\n");
    printf("  - Line 311: random_normalized() (1)\n");
    printf("  - Line 312: random_normalized() (1, stored in x_rand)\n");
    printf("  - Line 313: uses x_rand\n");
    printf("  - Line 314: uses x_rand\n");
    printf("  Total: 2 new rands\n\n");
    
    printf("Line 316 (f_func):\n");
    printf("  - random_normalized() (1)\n");
    printf("  Total: 1 rand\n\n");
    
    printf("Lines 319-321 (for k in 0..4):\n");
    printf("  - random_normalized() (4 times, once per k in f_func)\n");
    printf("  Total: 4 rands\n\n");
    
    printf("Lines 323-330 (if i %% (H*60) == 0):\n");
    printf("  - Only executes every 2,646,000 samples\n");
    printf("  - Multiple rand() calls\n");
    printf("  - For i < 441000: doesn't execute (would only execute at i=0)\n");
    printf("  - For i >= 441000: executes at i=441000\n\n");
    
    printf("Lines 338-386 (music block, if c >= 0 && c%%a==0 && c<=H*40):\n");
    printf("  - Multiple random_normalized() calls conditionally\n");
    printf("  - For i < 441000: c is negative, block skipped\n");
    printf("  - For i >= 441000: block executes at i=441000 (c=0)\n\n");
    
    printf("Lines 388-393 (for k in 0..10):\n");
    printf("  - random_normalized() inside f_func for K[k+8] (10 times)\n");
    printf("  - Actually wait, this is in the for loop but the inner f_func calls f_func with random_normalized\n");
    printf("  Total: 10 rands\n\n");
    
    printf("WAIT! Let me look at line 392 more carefully...\n");
    printf("Line 392 has f_func which takes random_normalized() - 0.5 as the last argument!\n");
    printf("So that's 10 more random_normalized() calls.\n\n");
    
    printf("Lines 396-412 (for k in 0..2):\n");
    printf("  - Multiple f_func calls, each with random_normalized()\n");
    printf("  - That's at least 3 f_func calls, so 3 more rands\n\n");
    
    printf("TOTAL per iteration (excluding conditional blocks): ~26 rand calls\n\n");
    
    printf("KEY INSIGHT:\n");
    printf("If the music block at i=441000 consumes a DIFFERENT number of random calls\n");
    printf("in C vs Rust, then all subsequent samples get a different random sequence!\n");
    
    return 0;
}
