#
# make a figure illustrating causint
#%
integer n1,n2
from param:	integer n1=30, n2=7
allocate:	real  data(n1,n2)
to history:	integer n1=30, n2=7

subroutine doit(data,n1,n2)
integer              n1,n2,  i1,i2
real            data(n1,n2)
call zero(n1*n2, data)
# in1:
data(n1/2,1) = 1.

call causint1( 0, 0, n1, data(1,1),  data(1,2) )  # C in1
call causint1( 0, 0, n1, data(1,2),  data(1,3) )  # CC in1

# in2:
data(n1/3,4) = 1.
data(2*n1/3,4) = -1.

call causint1( 0, 0, n1, data(1,4),  data(1,5) )  # C in2
call causint1( 0, 0, n1, data(1,5),  data(1,6) )  # CC in2
call causint1( 0, 0, n1, data(1,6),  data(1,7) )  # CCC in2

call hclose()

call srite('out', data, n1*n2*4)
return; end
