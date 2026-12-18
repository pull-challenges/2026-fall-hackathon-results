#include <stdio.h>
#include <stdlib.h>
#include <math.h>

#define D double
#define P 13

// Simulating the loop structure to understand the exact sequence
int main() {
    printf("=== Tracing C-style g_func loop structure ===\n\n");
    
    printf("For C code: for(int*p=V,l,h,i=0,j,k,m,n;i<15-5*a;i++,b=J+l,p=W+l)for(k=P,l=i*k;k--;){...}\n\n");
    
    printf("Iteration analysis (a=0, so max i=14):\n\n");
    
    for(int i = 0; i < 3; i++) {
        printf("--- Outer iteration i=%d ---\n", i);
        
        // Simulate the inner loop with k--
        printf("Inner loop: k starts at P=%d\n", P);
        printf("Inner loop executes with k values: ");
        
        // Simulate: for(k=P,l=i*k;k--;)
        int l = i * P;
        int k = P;
        int iter_count = 0;
        
        // The condition k-- evaluates the OLD value and then decrements
        // So loop body executes while k (pre-decrement) is > 0
        while(k--) {
            printf("%d ", k);  // k after decrement
            iter_count++;
        }
        printf("\n");
        printf("Total inner iterations: %d\n", iter_count);
        printf("l = i*P = %d*%d = %d\n", i, P, l);
        printf("Indices accessed: J[l+k] where k=0..%d = J[%d]..J[%d]\n", P-1, l, l+P-1);
        printf("Also accesses: p[0]..p[%d] and b[0]..b[%d]\n\n", P-1, P-1);
    }
    
    printf("=== Summary ===\n");
    printf("Inner loop uses k = 0 to P-1 (accessed in reverse order)\n");
    printf("l = i*P\n");
    printf("So J/W indices accessed per outer iteration i: [i*P+0] to [i*P+P-1]\n");
    
    return 0;
}
