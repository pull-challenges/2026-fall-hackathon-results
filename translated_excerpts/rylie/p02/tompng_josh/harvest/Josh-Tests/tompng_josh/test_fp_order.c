#include <stdio.h>
#include <math.h>

int main() {
    printf("Testing floating-point order dependency:\n\n");
    
    double arr1[5] = {0}, arr2[5] = {0};
    
    // Add in reverse order
    for (int j = 4; j >= 0; j--) {
        arr1[j] += pow(0.63, 7) * (100.0 + j);
    }
    
    // Add in forward order
    for (int j = 0; j < 5; j++) {
        arr2[j] += pow(0.63, 7) * (100.0 + j);
    }
    
    printf("Reverse order result: %.20f\n", arr1[2]);
    printf("Forward order result: %.20f\n", arr2[2]);
    printf("Are they equal? %s\n", arr1[2] == arr2[2] ? "YES" : "NO");
    
    // But they should be equal for this case... let me try with multiple accumulations
    printf("\n\nWith multiple accumulations (simulating real Phase 2):\n");
    
    for (int iter = 0; iter < 100; iter++) {
        for (int j = 4; j >= 0; j--) {
            arr1[j] += pow(0.63, iter) * (1.0 + j * 0.1);
        }
        
        for (int j = 0; j < 5; j++) {
            arr2[j] += pow(0.63, iter) * (1.0 + j * 0.1);
        }
    }
    
    printf("Reverse order final: %.20f\n", arr1[2]);
    printf("Forward order final: %.20f\n", arr2[2]);
    printf("Difference: %.2e\n", fabs(arr1[2] - arr2[2]));
    printf("Are they equal? %s\n", arr1[2] == arr2[2] ? "YES" : "NO");
    
    return 0;
}
