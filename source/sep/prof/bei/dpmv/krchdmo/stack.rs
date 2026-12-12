# Stack1 -- nearest neighbor Stack
#
# <in.H  Stack  slowfit=slowfit.H > out.H
#
#	slowfit.H  =	slowness(n1)  or  slowness(n1,n3)
#			
#	conjugate not coded yet.
#
#	mute=0
#	if( mute > 0)
#	  Data is weighted by sine squared inside a mute zone.
#	  The weight is zero above the line	t <       x * slope0
#	  The weight is one after the line      t >  tp + x * slopep
#	  Defaults:
#	  	slope0 = 1./1.45 = .69	sec/km
#	  	slopep = slope0
#	  	tp     = .150		sec
#
# keyword Stack
# JFC
#%
integer n1, n2, n3, esize
from history:	integer n1, n2, n3=1, esize
if (esize !=4)	call erexit('esize != 4')
allocate:	real data(n1,n2), modl(n1), slow(n1)

subroutine dumb( n1,n2,n3, data, modl, slow)
integer	i1,i2,i3, n1,n2,n3
real	data(n1,n2), modl(n1), slow(n1), o1,d1,o2,d2,o3,d3, x, x0
real	tp,tm, slope0, slopep, slopem
integer CDPtype, n2vel, mute,auxpar
from history:	real o1,d1, o2,d2, o3,d3
from history:	integer CDPtype=1
from par:	integer mute=0
if( mute > 0) {
	from par: real tp=.150, tm=.150, slope0=1./1.45, slopep=slope0, slopem=0
	}
call putch('label2','s','midpoint,km')
i1 = auxpar('n2','i', n2vel, 'slowfit')
if     ( n2vel == n3 )  call putlin('one velocity for each midpoint')
else if( n2vel == 1  )  call putlin('one velocity for whole line')
else			call erexit('velocity_n2 \= data_n3')
call putch( 'n2','i',1)
call hclose()

if(         n2vel != n3 )	call sreed( 'slowfit', slow, 4*n1)

do i3= 1, n3 {
	if( n2vel == n3 )	call sreed( 'slowfit', slow, 4*n1)

	call sreed( 'in', data, 4*n1*n2)

	call null( modl, n1)

	x0 = o2 + (d2/CDPtype)*((i3-1)-((i3-1)/CDPtype)*CDPtype)

	do i2= 1, n2 {	               x= x0 + d2*(i2-1)
		if( mute > 0)
			call mutter1( tp,slope0,slopep, o1,d1,x, data(1,i2),n1)

		call nmo1( 1, 1, slow, x, o1, d1, n1, modl, data(1,i2) )
		}
	call srite('out', modl, 4*n1) 
	}
return;	end

