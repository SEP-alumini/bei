# Synthetic velocity model.
#	Velmod   xmin=-1. xmax=4.5 tmax=4. > junk.H
#		vmax=100,  actually, smin=1/10.
#%
integer n1, n2, nt,nx,ns
from par:	integer nt=100, nx=30, ns=25
from par:	integer n1=nt, n2 = ns
allocate:	real  slow(n1,n2)

subroutine doit( n1,n2,nx,ns, slow)
integer i1,i2,n1,n2, nx,ns, is
real slow(n1,n2)
real o1,d1,o2,d2,x0,s0, dx,ds, xmin, xmax, vmin,vmax
real v1,v2,v3, s1,s2,s3, tmax

from par:	real  tmax=4., xmax=4.5, xmin=-1., vmin=.25, vmax=100
from par:	real  o1=0.,      d1=tmax/n1
from par:	real  x0=xmin,	  dx=(xmax-xmin)/(nx-1.)
from par:	real  s0=1./vmax, ds=(1./vmin-1./vmax)/(ns-1.)

from par:	real  o2=s0,      d2=ds

call putch('label2','s','slowness(km/sec)')
do i1=1,n1
	do i2=1,n2
		slow(i1,i2) = 0.

v1=.30;		v2=1.5;		v3=5.5;
s1=1/v1;	s2=1/v2;	s3=1/v3;

is = 1.5 + (s2-s0)/ds;	s2 = s0 + ds*(is-1)	# put s2 on mesh.
call putch('velmod s','f',s2)

is= max(1, min(ns, int(1.5+(s1-s0)/ds)));	slow(int(.25*tmax/d1), is) = 3.
is= max(1, min(ns, int(1.5+(s2-s0)/ds)));	slow(int(.47*tmax/d1), is) = 1.
is= max(1, min(ns, int(1.5+(s2-s0)/ds)));	slow(int(.10*tmax/d1), is) = 1.
is= max(1, min(ns, int(1.5+(s2-s0)/ds)));	slow(int(.75*tmax/d1), is) = 1.
is= max(1, min(ns, int(1.5+(s2-s0)/ds)));	slow(int(.94*tmax/d1), is) = 1.
is= max(1, min(ns, int(1.5+(s3-s0)/ds)));	slow(int(.65*tmax/d1), is) = 2.
call hclose()
call srite( 'out', slow , n1*n2*4)

return; end


