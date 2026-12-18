#include <stdio.h>
#include <stdlib.h>
#include <math.h>
#include <time.h>

#define H 44100
#define P 13
#define L sizeof(double)

int call_count = 0;

int my_rand() {
    call_count++;
    int val = rand();
    // Print first 20 and every 10000th
    if (call_count <= 20 || call_count % 10000 == 0) {
        fprintf(stderr, "rand_call %d: %d\n", call_count, val);
    }
    return val;
}

int main() {
    srand(42);
    
    // Simulate Phase 1 loops
    // for(k=P;k--;){...for(i=0;i<28098;i++) 7*random calls per iteration...}
    // 13 iterations (k) * 28098 iterations (i) * 7 rands = ~2.56M rand calls
    
    int phase1_rands = 13 * 28098 * 7;
    fprintf(stderr, "\nEstimated Phase 1 rand calls: %d\n", phase1_rands);
    
    // For now let's just count the total
    for (int i = 0; i < 50000; i++) {
        my_rand();
    }
    
    fprintf(stderr, "Total calls traced: %d\n", call_count);
    return 0;
}
