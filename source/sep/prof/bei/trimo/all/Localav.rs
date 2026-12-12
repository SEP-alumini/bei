# local averaging
#
# < in.H Localav j2=50 > out.H
#
#%
integer n1,n2
from history:	integer n1, n2
allocate:	real data(n1,n2), ave(n1)

subroutine doit( n1,n2, ave, data)
integer i1,i2,n1,n2, j2, it, j
real o2,d2
real  ave(n1), data(n1,n2)
from history:	real o2, d2
from par:	integer j2
d2 = d2*j2
to history:	real d2
call putch( 'n2', 'i', n2/j2)
call hclose()
call sreed( 'in',  data, n1*n2*4)
do i2= 1, n2, j2 {
	call zero( n1, ave)
	do j=0, j2-1 {
		if( i2+j > n2) break
		do i1=1,n1 {
			ave(i1) = ave(i1) + data(i1,i2+j)
			}
		}
	call srite( 'out', ave, n1*4)
	}
return; end

