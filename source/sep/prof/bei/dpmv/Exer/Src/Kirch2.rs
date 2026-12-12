#
# 	Kirchhoff modeling and migration.
# 	CONSTANT-OFFSET SECTIONS, v(z)= v0 + a*(t-tv0)**b  
#
#	Kirch2.x  < in.H conj=1 nh=1 h0=0 dh=1  v0=1.5 tv0=0 a=0 b=0  > out.H
#
#	conj=0 means model.  conj=1 means migrate.
#
#%	keyword Kirchhoff constant offset prestack modeling migration

integer n1, n2
from history:	integer n1, n2
allocate:	real  modl(n1,n2), data(n1,n2), vel(n1), aa(n1,n2)
allocate:	integer  itt(n1,n2)


subroutine submain( n1,n2, data, modl, vel, itt,aa)

integer i1,i2,n1,n2, iseed,  conj, mh,nh,ih, n3, it,iz,ix, itt(n1,n2), idiv
real modl(n1,n2), data(n1,n2), vel(n1), aa(n1,n2), o3,d3
real o1,d1,d2, t,t0,dt,dx, tmax,vmax,hmax,  tv0,v0, a,b, h0,dh,h, x,z,z2,x2,s2

from par:	integer conj=1
from par:	real	v0=1.5, tv0=0, a=0, b=0
from history:	real	o1:t0, d1:dt, d2:dx

from either:	integer	n3:nh=1
from either:	real	o3:h0=0, d3:dh=1


if(conj.eq.0) {
  call putch('n3','i',nh)
  call putch('o3','f',h0)
  call putch('d3','f',dh) }
else {
  call putch('n3','i',1)
  call putch('o3','f',0)
  call putch('d3','f',1) 
}

call hclose()


# Make velocity model...
do i1=1,n1 { t= (i1-1)*dt + t0;
	if(t.lt.tv0) { vel(i1)= v0 }
	else { vel(i1)= v0 + a*(t-tv0)**b }
}

# Find max offset required for traveltime table...
tmax= (n1-1)*dt+t0;	vmax=0.;
do i1=1,n1 { vmax= max(vmax,vel(i1)) }
hmax= 2*0.5*vmax*tmax;  	mh= hmax/dx + 1.5;	mh= min(mh,n2);

# Precompute traveltime & amplitude tables...
do i1=1,n1 { z= 0.5*( (i1-1)*dt+t0 );  z2=z*z;  s2=1./vel(i1)**2;
  do ix=1,mh { x= (ix-1)*dx;  x2= x*x;  t= sqrt(z2 + x2*s2);
	itt(i1,ix)= (t-t0)/dt+1.5;	aa(i1,ix)= sqrt(z)/(t+dt);
} }

# Read input image/data
if( conj == 0 ) { call sreed( 'in',  modl, n1*n2*4) }

# Loop over constant offset sections...
do ih=1,nh { h= (ih-1)*dh + h0

	if(conj.eq.1) { call sreed('in', data, n1*n2*4) }

	call kirch2(conj, 0, ih,h, dx, itt,aa, modl, n1,n2, mh, data)

	if( conj == 0 ) { call srite( 'out',  data, n1*n2*4) }

	write(0,*) 'Completed constant offset section ',ih, '    of', nh
}

if(conj.eq.1) { call srite( 'out',  modl, n1*n2*4) }

999 continue
return; end
