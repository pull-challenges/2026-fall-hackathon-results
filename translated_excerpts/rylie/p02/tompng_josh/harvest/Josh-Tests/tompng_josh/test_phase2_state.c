#include <stdio.h>
#include <stdlib.h>
#include <string.h>

// Check if Phase 2 output could differ based on random state

#define H 44100
#define P 13
#define L sizeof(double)

int main() {
    printf("Phase 2 structure analysis:\n");
    printf("g_func(1) is called once per X value\n");
    printf("It iterates over 15 values of i, then 13 values of k\n");
    printf("For each (i,k), it computes: a = i*P + (k+i)%%P\n\n");
    
    printf("Value of 'a' for all (i,k) pairs:\n");
    for (int i = 14; i >= 0; i--) {
        for (int k = 12; k >= 0; k--) {
            int a = i * P + (k + i) % P;
            if (k == 12) printf("i=%2d: ", i);
            printf("%3d ", a);
        }
        printf("\n");
    }
    
    printf("\nAll 'a' values are in range [0, 194], fitting in W[0..195]\n");
    printf("But the random calls in g_func(1) populate J[a], and their random state\n");
    printf("depends on how many random numbers were consumed BEFORE g_func(1)\n");
    
    printf("\nRandom calls BEFORE g_func(1):\n");
    printf("1. Phase 1 (k=0..12, i=0..28097): f_func calls with random_normalized()\n");
    printf("   Each f_func: (s[]={0}; for i in range: ...\n");
    printf("   That's 28098 iterations * 7 rands = 196686 rands per k\n");
    printf("   Total Phase 1: 196686 * 13 = 2,555,918 rands\n");
    printf("2. g_func(0): 15 i-values * 13 k-values * ~6-8 rands each\n");
    printf("   Rough estimate: 15*13*7 = 1,365 rands\n");
    printf("3. Then g_func(1) uses more rands\n\n");
    
    printf("So g_func(1) is always called at the same point in the random sequence,\n");
    printf("regardless of X. Thus g_func(1)'s output should not depend on X.\n");
    
    return 0;
}
