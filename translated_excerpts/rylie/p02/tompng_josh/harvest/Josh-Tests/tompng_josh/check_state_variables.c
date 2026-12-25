#include <stdio.h>

int main() {
    int H = 44100;
    
    // State variables that persist across iterations:
    // Q, S, T (floating point - accumulated each iteration)
    // M[6] (floating point state from f_func)
    // K[18][6] (floating point state from f_func, 4 of them in main loop)
    // O[10] (floating point - modified conditionally by music block)
    
    printf("State variables in main loop:\n");
    printf("1. Q, S, T - modified each iteration\n");
    printf("2. M[6] - f_func state, modified each iteration\n");
    printf("3. K[18][6] - multiple f_func states\n");
    printf("4. O[10] - modified conditionally in music block\n");
    printf("5. n[256] - note array, modified in music block\n");
    printf("6. o - counter in music block\n");
    printf("7. l, m, t, u - set once at i=0\n\n");
    
    printf("For X=10, the loop runs i=0 to i=440999\n");
    printf("For X=20, the loop runs i=0 to i=881999\n\n");
    
    printf("At i=441000 (music block first executes for X=20):\n");
    printf("- O[10] array might be modified differently\n");
    printf("- This affects line 392: g += ... f_func(..., O[k])\n");
    printf("- Which affects the output calculation\n\n");
    
    printf("But samples 441000-441008 match! So that's not it...\n\n");
    
    printf("Wait. Let me check the loop unrolling or optimization issues.\n");
    printf("Or maybe there's an issue with how array bounds are checked?\n");
    
    return 0;
}
