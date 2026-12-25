#include <stdio.h>
#include <stdlib.h>
#include <math.h>

#define H 44100
#define P 13
#define L sizeof(double)

double *I[13], *J[195];
int U[6], V[13], W[195];

int main() {
    // Simulate Phase 1: Initialize V array
    for (int k = 0; k < P; k++) {
        V[k] = 28098;
        printf("V[%d] after Phase 1: %d\n", k, V[k]);
    }
    
    // Phase 2: Simulate modifying V
    // for(k=P;k--;){I[k]=calloc(3e5,L);for(i=15;i--;){a=i*P+(k+i)%P;b=r%3000;
    // for(j=W[a];j--;V[k]=fmax(V[k],j+b+1))I[k][j+b]+=J[a][j]*pow(.63,i);} }
    
    printf("\nPhase 2 would modify V[k] = max(V[k], j+b+1) for various j and b values\n");
    printf("where b = rand() %% 3000, so b can be 0 to 2999\n");
    printf("If W[a] is large, j can be large, so j+b can exceed the initial V[k]=28098\n");
    
    // Test case: if W[a] = 50000 and b = 2000, then max j+b could be ~52000
    // This would set V[k] = 52000
    // Which means later in the main loop, when we use V[k], we might read beyond allocated arrays
    
    return 0;
}
