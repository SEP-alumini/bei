#
# 	Transpose the 2-3 axes...  IN CORE!  (dumb)
#
#	Transp23.x  < in.H   > out.H
#
#%	david	5/93

integer n1, n2, n3
from history:	integer n1, n2, n3
allocate:	real  data(n1,n2,n3), transp(n1,n3,n2)


subroutine submain( n1,n2,n3, data, transp)

integer i1,i2,i3, n1,n2,n3
real data(n1,n2,n3), transp(n1,n3,n2)
real o1,d1, o2,d2, o3,d3

from history:	real	o1,d1, o2,d2, o3,d3



# Fix output transposed axes values...

call putch('n2','i',n3)
call putch('o2','f',o3)
call putch('d2','f',d3)

call putch('n3','i',n2)
call putch('o3','f',o2)
call putch('d3','f',d2)

call hclose()



# Read input image/data into CORE MEMORY!
call sreed( 'in',  data, 4*n1*n2*n3 )


# Transpose the 2-3 axes...
do i3=1,n3 { do i2=1,n2 { do i1=1,n1 {

	transp(i1,i3,i2)= data(i1,i2,i3)
}}}


# Write out transposed data...
call srite( 'out', transp, 4*n1*n2*n3 )



return; end

