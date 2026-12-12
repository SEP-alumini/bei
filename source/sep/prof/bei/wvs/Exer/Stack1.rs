# Stack1 -- nearest neighbor Stack
#
# <in.H  Stack  slowfit=slowfit.H  n3=1 > out.H
#
#	slowfit.H  =	slowness(n1)  or  slowness(n1,n3)
#			
#	conjugate not coded yet.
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
integer CDPtype, n2vel
from history:	real o1,d1, o2,d2, o3,d3
from history:	integer CDPtype=1
call putch( 'n3','i', 1)
call putch( 'n2','i',n3)
call putch( 'o2','f',o3)
call putch( 'd2','f',d3)
call putch('label2','s','midpoint,km')
i1 = auxpar('n2','i', n2vel, 'slowfit')
if     ( n2vel == n3 )  call putlin('one velocity for each midpoint')
else if( n2vel == 1  )  call putlin('one velocity for whole line')
else			call erexit('velocity_n2 != data_n3')
call hclose()

if(         n2vel != n3 )	call sreed( 'slowfit', slow, 4*n1)

do i3= 1, n3 {
	if( n2vel == n3 )	call sreed( 'slowfit', slow, 4*n1)

	call sreed( 'in', data, 4*n1*n2)

	call null( modl, n1)

	x0 = o2 + (d2/CDPtype)*((i3-1)-((i3-1)/CDPtype)*CDPtype)

	do i2= 1, n2 {	               x= x0 + d2*(i2-1)

		call nmo1( 1, 1, slow, x, o1, d1, n1, modl, data(1,i2) )
		}
	call srite('out', modl, 4*n1) 
	}
return;	end

