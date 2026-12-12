void nmo( n1,n12,n2,ntrp, data, modl, vel,o1,d1,o2,d2,o12,d12)

int   n1,n12,n2,ntrp;
float *data, *modl, *vel;
float o1,d1,o2,d2,o12,d12;

{

int   conj,i1,i2,i3;
int   CDPtype,n2vel,n2o,i,n1p,j,i1p;
float x,x0,o1p,d1p,s;
float *junk2, *junk, *trace, *slow;
float *pass1, *pass2;

junk2 = (float*)malloc((n1*ntrp)*sizeof(float));
junk  = (float*)malloc(n1*n2*sizeof(float));
trace = (float*)malloc(n1*sizeof(float));
slow  = (float*)malloc(n1*sizeof(float));
pass1 = (float*)malloc(n1*sizeof(float));
pass2 = (float*)malloc(n1*sizeof(float));


n2o = n2+5;
conj=1;
CDPtype=1;
n1p=n1*ntrp;


/*  Velocity Interpolation */

o1p=o12;
d1p=d12/ntrp;


for (i1=0 ; i1<n1; i1++)
 {
 if (i1 < n1-1) 
	 s= (vel[i1+1]-vel[i1])/d12;
 i1p= (i1)*ntrp ;
 junk2[i1p]= vel[i1];
 for (j=0; j<ntrp-2; j++) 
	 junk2[i1p+j]= vel[i1] + s*j*d1p;
}
junk2[n1p-1] = junk2[n1p-2];



/* Conversion to slowness and windowing */



for (i1=0; i1<n1; i1++)
{
	slow[i1] = 1/junk2[i1];
}


/* NMO - Part */

for (i1=0; i1<n1; i1++)
 for (i2=0; i2<(n2+4); i2++)
       modl[n1*i2+i1] = 0.0;

i3=1;

x0= o2 + (d2/CDPtype)*((i3-1)-((i3-1)/CDPtype)*CDPtype);

for (i1=0; i1<n1; i1++)
     trace[i1] = 0.0;


for (i2=0; i2<n2; i2++)
 {
 x=  x0 + d2*(i2-1);

 for (i1=0; i1<n1; i1++)
     pass1[i1] = 0.0 ;
 for (i1=0; i1<n1; i1++)
     pass2[i1] = data[n1*i2+i1] ;

 nmo1( conj, 0, slow, x, o1, d1, n1, pass1,pass2 );

 nmo1( 1, 1, slow, x, o1, d1, n1, trace, pass1);

 for (i1=0; i1<n1; i1++)
  {
     if (i2==0)
        modl[i1] = pass1[i1]*0.4;
     modl[n1*i2+i1] = pass1[i1]*1.6;
  }

}


for (i1=0; i1<n1; i1++)
    modl[n1*(n2+2) +i1] = trace[i1]*0.3;

}
