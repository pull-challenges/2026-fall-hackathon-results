#include <stdio.h>
#include <stdlib.h>
#include <math.h>
#include <string.h>

#define H 44100
#define P 13
#define L sizeof(double)

double *I[13], *J[195];
int U[6], V[13], W[195];

int rand_calls = 0;
int my_rand() {
    rand_calls++;
    return rand();
}

int main(int X_val) {
    srand(42);
    X_val = X_val * H;  // X_val in samples
    
    // Skip Phase 1 and Phase 2 initialization (we care about main loop)
    // Count rand calls up to iteration 441000 and 441010
    
    printf("Tracing rand() calls in main loop for X=%d\n", X_val / H);
    
    // We'll count the rand() calls in the range [441000, 441020]
    // But first, we need to run through 441000 iterations to get to the right point
    
    // For now, just count total calls needed
    int main_loop_rand_calls_per_iter = 0;
    
    // Rough estimate: in main loop per iteration:
    // - 3 times: rand() % P and random_normalized()
    // - 4 times: f_func calls with random_normalized()
    // - 1 time: if(i % ...) block with more rands
    
    printf("Need to trace actual execution\n");
    return 0;
}
