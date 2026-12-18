#include<math.h>
#include<time.h>
#include<stdio.h>
#include<stdlib.h>
#define D    double
#define r      rand()
#define R (D)r/RAND_MAX
#define E(i)t=s[i];s[i]=(\
s[i]*x-s[i+1]*y)*f[i/2]+v;s[i+                                1]=(t*y+s[i+1]*x)*                                 f[i/2];
D F(D*s,D e,D x,D y,D v){D f[]={e,                       e*e,e*e*e},t ; E(0)E(2)E(4)                        return sqrt(
1-e)*20*(s[0]-2*s[2 ]+s[4]);}D*I[13],*J[           195],K[18][6],M[6] , N[3],O[10],Q,S,T;              int U[6],V[13],W[
195],H=44100,X,SEED,P=13,L=sizeof(D);void G(int a){D**b=I,*o,g,c,d,e,f;for(int*p=V,l,h,i=0,j,k,m,n;i<15-5*a;i++,b=J+l,p=
W+l)for(k=P,l=i*k;k--;){h=r%P;c=a?(d=R*H/2,e=1,f=1+R/5,.3):(d=(.2+R)*H/3*pow(1.1,i),e=1.2+R/10,f=1.3+R/5,.5);if(r%2)g=e,
e=f,f=g;g=c+R;c+=R;J[l+k]=o=calloc(W[l+k]=j=fmax(p[k]/e,p[h]/f+d)+1,L);while(j--)m=j*e,n=fmax(j-d,0)*f,o[j]=g*(m<p[k]?b[
k][m]:0)+c*(n<p[h]?b[h][n]:0);}}int main(int _,char**A ) { D x,y,z,e,f[7],g;int a,b,c,d,i,j,k,h[]={750912,619552,553760,
685360},n[256],o,l,m,t,u;char*v="sound.wav",*B;srand(42); printf("SEED SET TO 42\n"); printf("After srand(42), next rand() = %d\n", r); srand(42); printf("Next rand() = %d\n", r);
X=10*44100; printf("X (duration) = %d\n", X);
for(k=P;k--;){D s[6]={0}; I[k]=calloc( V [ k ] = j= 28098,L) ;for(i=0 ;i<j;i++)I[k][i]=F(s,.998,.9995     ,.0316,R-.5)*    pow(.1    ,i*8.
/H)-8e-6 ;}
printf("Phase 1 complete. I[0][0] = %.15e, I[0][1] = %.15e\n", I[0][0], I[0][1]);

G(0) ;
printf("G(0) complete\n");

for(k=P;k--;){I[k]=calloc(3e5,L);for(i=15;i--;){a       =i*P+(k+i)%P;    b=r%    3000 ;
for(j=W[    a];j--;V     [ k ]=    fmax(V[k],j+b+1))I[    k][j+b]+=J[a][j]*pow(.63       ,i);} } 
printf("Phase 2 complete. I[0][0] = %.15e, I[0][1] = %.15e\n", I[0][0], I[0][1]);

G(1);
printf("G(1) complete\n");

// First iteration, first sample
i=0;
for(k=3;k--;U[k]++){if(!(j=U[k+3])    ||U[k]>W[j])j=U[k+3]=4*P+r%(6*P), N[k]=1      +R/3,U[k]=0;a    =U[k]*N[k];f[k]=a<W[j]    ?J[    j][a]: 0 ;}
printf("After k loop: f[0]=%.15e, f[1]=%.15e, f[2]=%.15e\n", f[0], f[1], f[2]);

Q=Q*    .96+R-.5;S= S*.99+              (x=R-.5);    T=T*.8+x; 
printf("Q=%.15e, S=%.15e, T=%.15e, x=%.15e\n", Q, S, T, x);

e=F(M,.7,    .71,.71,R-.5)*.6+11*(    M[1]-    2*M[3]+M[5]);
printf("e=%.15e\n", e);

for(k=4;k--;)f[k+3]=F(K[k],    1-1e-5,1,0,R-.5);
printf("f[3]=%.15e, f[4]=%.15e, f[5]=%.15e, f[6]=%.15e\n", f[3], f[4], f[5], f[6]);

// First sample k=1
k=1;
{j=2*k-1;x=f[0]+(f[1]+f[2])/2+(f[1]-f[2])*j/5;
printf("First sample k=%d: j=%d, x=%.15e\n", k, j, x);
y=F(K[k+4],1-1e-4,1,0,fabs(x));
printf("y=%.15e\n", y);
x+=y*T/1e4+F(K[k+6],1-5e-5,1,0,y)*e/1e7+(Q*pow(1.5,f[3]+j*f[5]/9)+S*pow(1.5,f[4]+j*f[6]/9))/32;
printf("x after modulation=%.15e\n", x);
x=x/ 9 +g/400;
printf("x after final scaling=%.15e\n", x);
z=fmin(i/1e5,fmin((X-i ) /2e5,1));
printf("z=%.15e\n", z);
double sample = z*z*(3-2*z)*x/sqrt(1+x*x)*32768;
printf("sample (double)=%.15e\n", sample);
int j_int = sample;
printf("sample (as i32)=%d\n", j_int);
printf("byte1 (sample & 0xff)=%d (0x%02x)\n", j_int & 0xff, j_int & 0xff);
printf("byte2 ((sample>>8) & 0xff)=%d (0x%02x)\n", (j_int >> 8) & 0xff, (j_int >> 8) & 0xff);
}
}
