# <in.H  Mutter  [options] > out.H
#  Data is weighted by sine squared inside a mute zone.
#  The weight is zero above the line	t <       x * slope0
#  The weight is one after the line     t >  tp + x * slopep
#  Suggested defaults: slopep = slope0= 1./1.45 sec/km;  tp=.150 sec
#
#  Defaults:
#  	slope0 = 1./1.45 = .69	sec/km
#  	slopep = slope0
#  	tp     = .150		sec
#
# keyword mute
# JFC
#%
integer n1, n2, n3, esize
from history:	integer n1, n2, n3, esize
if (esize !=4)	call erexit('esize != 4')
allocate:	real data(n1,n2)

subroutine dumb( n1,n2,n3, data)
integer	i1,i2,i3, n1,n2,n3
real	data(n1,n2), o1,d1,o2,d2, x
real	tp,tm, slope0, slopep, slopem
	        integer CDPtype
from history:	integer CDPtype=1
from history:	real o1,d1, o2,d2
from par:	real tp=.150, tm=.150
from par:	real slope0=1./1.45, slopep=slope0, slopem=0
call hclose()	# no more putch

do i3= 1, n3 {
	call sreed('in', data, 4*n1*n2)

	x= o2 + (d2/CDPtype)*((i3-1)-((i3-1)/CDPtype)*CDPtype)

	call mutter( tp, slope0,slopep, d1,d2, o1,o2, data,n1,n2)
	call srite( 'out', data, 4*n1*n2) 
	}
return;	end
