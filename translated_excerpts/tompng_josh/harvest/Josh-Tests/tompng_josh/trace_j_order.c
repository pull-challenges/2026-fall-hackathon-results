// Verify that C's loop: for(j=W[a];j--;...)
// means j starts at W[a]-1 and counts down to 0

#include <stdio.h>

int main() {
    int W[10] = {5, 7, 3, 9, 2, 1, 4, 6, 8, 10};
    int a = 3;
    
    printf("C-style loop: for(j=W[a];j--;...)\n");
    printf("  W[%d] = %d\n\n", a, W[a]);
    
    printf("  j values in order: ");
    // Simulate: for(j=W[a];j--;...) 
    for(int j=W[a];j--;) {
        printf("%d ", j);
    }
    printf("\n");
    
    // Now Rust style
    printf("\nRust-style loop: for j in 0..w_a\n");
    printf("  w_a = %d\n\n", W[a]);
    
    printf("  j values in order: ");
    for(int j=0;j<W[a];j++) {
        printf("%d ", j);
    }
    printf("\n");
    
    return 0;
}
