#include <stdio.h>

#define P 13

int main() {
    printf("=== Checking vk and vh source ===\n\n");
    
    printf("C code inside g_func innermost loop:\n");
    printf("for(k=P,l=i*k;k--;){...}\n");
    printf("    ...  j=fmax(p[k]/e, p[h]/f+d)+1\n\n");
    
    printf("Where p initially points to V (int array)\n");
    printf("After i=0, p=W+0 (int array)\n");
    printf("After i=1, p=W+13 (int array)\n\n");
    
    printf("So:\n");
    printf("i=0: p[k] reads V[k], p[h] reads V[h]\n");
    printf("i=1: p points to W+0, so p[k] reads W[0+k], p[h] reads W[0+h]\n");
    printf("i=2: p points to W+13, so p[k] reads W[13+k], p[h] reads W[13+h]\n\n");
    
    printf("Your Rust code:\n");
    printf("let (vk, vh) = if i == 0 {\n");
    printf("    (V[k] as f64, V[h] as f64)\n");
    printf("} else {\n");
    printf("    (W[read_l + k] as f64, W[read_l + h] as f64)\n");
    printf("}\n\n");
    
    printf("With read_l = (i-1)*P:\n");
    printf("i=1: read_l=0, reads W[0+k] and W[0+h] ✓\n");
    printf("i=2: read_l=13, reads W[13+k] and W[13+h] ✓\n\n");
    
    printf("This looks CORRECT!\n");
    
    return 0;
}
