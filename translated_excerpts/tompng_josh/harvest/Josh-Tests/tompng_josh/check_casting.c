#include <stdio.h>
#include <stdlib.h>

int main() {
    printf("=== C implicit casting vs Rust explicit floor ===\n\n");
    
    // In C: double is implicitly cast to size_t
    double vals[] = {5.1, 5.9, -0.5, 0.0, 100.999};
    
    for(int i = 0; i < 5; i++) {
        double d = vals[i];
        
        // C implicit cast (truncation)
        size_t c_result = (size_t)d;
        
        printf("%.2f -> (size_t) = %zu\n", d, c_result);
    }
    
    printf("\nFor positive doubles, truncation and floor are the same.\n");
    printf("calloc(j, L) where j is size_t truncates the double.\n");
    
    return 0;
}
