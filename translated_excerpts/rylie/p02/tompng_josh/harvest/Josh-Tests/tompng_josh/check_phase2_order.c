#include <stdio.h>
#include <stdlib.h>
#include <math.h>

// C loop: for(j=W[a];j--;...) means j starts at W[a]-1 and decrements
// Rust loop: for j in 0..w_a means j starts at 0 and increments

int main() {
    printf("Demonstration of FP accumulation order dependency:\n\n");
    
    // Simulate a small Phase 2 j-loop
    double j_arr[10];
    for (int i = 0; i < 10; i++) {
        j_arr[i] = (i + 1) * 0.1;  // 0.1, 0.2, ..., 1.0
    }
    
    double result1 = 0.0, result2 = 0.0;
    
    // Forward order (like Rust)
    for (int j = 0; j < 10; j++) {
        result1 += j_arr[j] * 0.63;
    }
    
    // Backward order (like C)
    for (int j = 9; j >= 0; j--) {
        result2 += j_arr[j] * 0.63;
    }
    
    printf("Forward order:  %.20f\n", result1);
    printf("Backward order: %.20f\n", result2);
    printf("Difference: %.2e\n", fabs(result1 - result2));
    printf("Equal? %s\n", result1 == result2 ? "YES" : "NO");
    
    return 0;
}
