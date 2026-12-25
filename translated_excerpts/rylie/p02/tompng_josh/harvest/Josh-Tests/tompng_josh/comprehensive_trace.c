#include <stdio.h>

#define P 13

int main() {
    printf("=== Comprehensive trace of g_func phases ===\n\n");
    
    printf("BEFORE g_func(0):\n");
    printf("V[k] initialized to 28098 for all k\n");
    printf("I[k] arrays filled with data\n\n");
    
    printf("g_func(0) iterations (i=0 to 14):\n");
    printf("For each i:\n");
    printf("  For each k:\n");
    printf("    Write J[i*P+k] = newly allocated array\n");
    printf("    Write W[i*P+k] = size of that array\n");
    printf("    Read from p[k] and p[h] (from V on first iteration)\n");
    printf("    Read from b[k][m] and b[h][n] (from I on first iteration)\n\n");
    
    printf("After g_func(0):\n");
    printf("J[0..194] allocated and filled (15 iterations * 13 slots each)\n");
    printf("W[0..194] contains sizes\n");
    printf("V[k] unchanged (never written in g_func)\n\n");
    
    printf("Phase 2 (between g_func(0) and g_func(1)):\n");
    printf("For k=0..12:\n");
    printf("  Allocate new I[k] with 300000 elements\n");
    printf("  For i=0..14:\n");
    printf("    a = i*P + (k+i)%P\n");
    printf("    Read W[a] and J[a] (from g_func(0))\n");
    printf("    Write to new I[k] by accumulating J[a] data\n");
    printf("    Update V[k] = max(V[k], offset+size)\n");
    printf("  After this loop, V[k] is updated with new max value\n\n");
    
    printf("g_func(1) iterations (i=0 to 9, since 15-5*1=10):\n");
    printf("For each i:\n");
    printf("  For each k:\n");
    printf("    Write J[i*P+k] = newly allocated array\n");
    printf("    Write W[i*P+k] = size of that array\n");
    printf("    Read from p[k] and p[h] (from UPDATED V on first iteration)\n");
    printf("    Read from b[k][m] and b[h][n] (from updated I on first iteration)\n\n");
    
    printf("Critical: In g_func(1), V[] has CHANGED from Phase 2!\n");
    printf("So the values read in g_func(1) are different from g_func(0)!\n");
    
    return 0;
}
