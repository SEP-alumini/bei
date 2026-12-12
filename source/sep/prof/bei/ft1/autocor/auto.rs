# make autocorrelation
# <in.H auto sides=1
#%
integer n1,n2
from history:	integer n1,n2=1
allocate:	real xx(n1), back(n1), auto(n1+n1)

subroutine goodie( n1, n2, xx, back, auto)
integer i1,i2, n1,n2, sides
real xx(n1), back(n1), auto(n1+n1)
from par:	integer sides=1
if( sides == 1 )
	call putch('n1','i',n1)
else
	call putch('n1','i',n1+n1-1)
call hclose()
do i2=1,n2 {
	call sreed('in', xx, 4*n1)
	do i1=1,n1
		back(n1-i1+1) = xx(i1)
	call convolve( n1, xx, n1, back, auto)
	if( sides == 1 )
		call srite('out', auto(n1), 4*n1)
	else	
		call srite('out', auto(1), 4*(n1+n1-1))
	}
return; end

#       convolution:    Y(Z) = X(Z) * B(Z)
#
subroutine convolve( nb, bb, nx, xx, yy )
integer nb      # number of coefficients in filter
integer nx      # number of coefficients in input
                # number of coefficients in output will be nx+nb-1
real    bb(nb)  # filter coefficients
real    xx(nx)  # input trace
real    yy(1)   # output trace
integer ib, ix, iy, ny
ny = nx + nb -1
#call null( yy, ny)
do iy=1,ny
	yy(iy) = 0.
do ib= 1, nb
        do ix= 1, nx
                yy( ix+ib-1) = yy( ix+ib-1) + xx(ix) * bb(ib)
return; end
