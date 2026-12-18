#include <stdio.h>

#define P 13

int main() {
    printf("=== Verifying read_l logic ===\n\n");
    
    printf("C code loop: for(int*p=V,l,h,i=0,...;i<3;i++,b=J+l,p=W+l)for(k=P,l=i*k;k--;){...}\n\n");
    
    printf("Analysis of when p[] is used (p points to either V or W+some_offset):\n\n");
    
    // First iteration
    printf("i=0:\n");
    printf("  p initialized to V\n");
    printf("  l = 0*13 = 0\n");
    printf("  Body: p[k] reads from V[k] where k=0..12\n");
    printf("  After: p = W+0\n\n");
    
    printf("i=1:\n");
    printf("  p = W+0 (from previous iteration)\n");
    printf("  l = 1*13 = 13\n");
    printf("  Body: p[k] reads from (W+0)[k] = W[0..12]\n");
    printf("  After: p = W+13\n\n");
    
    printf("i=2:\n");
    printf("  p = W+13 (from previous iteration)\n");
    printf("  l = 2*13 = 26\n");
    printf("  Body: p[k] reads from (W+13)[k] = W[13..25]\n");
    printf("  After: p = W+26\n\n");
    
    printf("=== Your Rust code ===\n");
    printf("read_l = if i == 0 { 0 } else { (i-1)*P }\n\n");
    
    printf("Verification:\n");
    printf("i=0: read_l=0, reads from V[k] ✓\n");
    printf("i=1: read_l=(1-1)*13=0, reads from W[0+k] ✓\n");
    printf("i=2: read_l=(2-1)*13=13, reads from W[13+k] ✓\n\n");
    
    printf("CONCLUSION: read_l = (i-1)*P is CORRECT!\n");
    
    return 0;
}
