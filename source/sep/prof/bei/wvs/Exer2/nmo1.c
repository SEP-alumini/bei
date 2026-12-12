#include<math.h>

void nmo1( adj, add, slow,    x, t0, dt, n,zz,  tt )

int  adj,add,n;
float x,t0,dt;
float *slow, *zz, *tt;

{

int  it,iz;
float xs,t,z,wt;

if( add == 0 )
{
        if( adj == 0 )
          {
          for (it=0; it<n; it++)
              tt[it] = 0.0 ;
           }
         else 
          {
          for (iz=0; iz<n; iz++)
              zz[iz] = 0.0;
         }
}


for (iz=0; iz<n; iz++)
{
 z = t0 + dt*(iz);
 xs = x * slow[iz];
 t = sqrt ( z * z + xs * xs) + 1.e-20;
 wt = z/t * (1./sqrt(t)); 
 it = 1 + .5 + (t - t0) / dt;
 
 if (it<=n-1)
    {
    if (adj == 0)
       {
       tt[it] = tt[it] + zz[iz] * wt;
       }
    else
       {
       zz[iz] = zz[iz] + tt[it] * wt;
       }
}
}
}
