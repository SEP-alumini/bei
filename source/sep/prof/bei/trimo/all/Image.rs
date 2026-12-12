# Synthetic model to be migrated.
#	Syn n1=300 n2=200 vel=1.5 j2=1
#%
integer n1, n2
from par:	integer n1=300, n2=200
allocate:	real  zz(n1,n2)

subroutine doit( n1,n2, zz)
integer i1,i2,n1,n2, iseed, nh, ls, le, j2
real zz(n1,n2)
real o1,d1,o2,d2, d2od1
from par:	integer iseed=1991, nh=n2/3, j2=1
from par:	real	d1=.01, d2=.04
from par:	real	o1=.0,  o2=.0
do i1=1,n1
	do i2=1,n2
		zz(i1,i2) = 0.
do i2=1,j2 {					# spikes to hyperbolas.
#	zz(	1*n1/5,	i2 + n2/2	)	= -1.
	zz(	2*n1/4,	i2 + n2/3	)	= -1.
	zz(	5*n1/6,	i2 + n2/5	)	=  1.
	zz(   (1*n1)/7,	i2 + (9*n2)/10	)	=  1.
	}
ls = .33 * n2
le = .67 * n2
              d2od1 = (.5*n1)/n2
        i1  = d2od1
d2od1 = i1
do i2= ls, le					# dipping bed
	zz( int(.65*n1 + (i2-ls)*d2od1),  i2) = .3

i1 = .3*n1
do i2=1,n2 					# flat bed
	zz(i1,i2) = zz(i1,i2) + .3

to history:	real o1,d1,o2,d2
call hclose()
call srite( 'out', zz, n1*n2*4)

return; end


