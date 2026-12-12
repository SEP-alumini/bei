#
# 	Kirchhoff modeling and migration.
# 	ZERO-OFFSET, v(z)= v0 + a*(t**b)  
#
#	Kirch1.x  < in.H conj=1   v0=1.5 tv0=0 a=0 b=0  > out.H
#
#	conj=0 means model,  conj=1 means migrate.
#%

integer n1, n2
from history:	integer n1, n2
allocate:	real  modl(n1,n2), data(n1,n2), vel(n1)


subroutine submain( n1,n2, data, modl, vel)

integer i1,i2,n1,n2, iseed,  conj, mh
real modl(n1,n2), data(n1,n2), vel(n1)
real o1,d1,d2, t,t0,dt,dx, tmax,vmax,hmax,  tv0,v0, a,b

from par:	integer conj=1
from par:	real	v0=1.5, tv0=0, a=0, b=0
from history:	real	o1:t0, d1:dt, d2:dx

call hclose()

# Read input image/data
if( conj == 0 )
	call sreed( 'in',  modl, n1*n2*4)
else
	call sreed( 'in',  data, n1*n2*4)

# Make velocity model...
do i1=1,n1 { t= (i1-1)*dt + t0;
	if(t.lt.tv0) { vel(i1)= v0 }
	else { vel(i1)= v0 + a*(t-tv0)**b }
}

tmax= (n1-1)*dt + t0
do i1=1,n1 { vmax= max(vmax, vel(i1)) }
hmax= 0.5*vmax*tmax;  mh= hmax/dx + 1.5;  mh= min(mh,n2);

call kirch1( conj, 0, vel, t0,dt,dx, modl, n1,n2, mh, data)

if( conj == 0 )
	call srite( 'out',  data, n1*n2*4)
else
	call srite( 'out',  modl, n1*n2*4)

999 continue
return; end


