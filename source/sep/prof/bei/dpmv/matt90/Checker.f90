! Checkerboard mask
!	<in.H Checker > out.H
!%
use sep

implicit none
integer 				:: n1, n2, n3, i1, i2, i3
real, dimension (:), allocatable	:: tim, phi
real, dimension (:,:), allocatable	:: data
real					:: xpt, d1, d2

call sep_init ()
call from_history (n1, n2)
call from_history ("n3", n3, 1)

call from_history ("d1", d1)
call from_history ("d2", d2)
call sep_close ()

allocate (tim (n1), phi (n1), data(n1,n2))

tim = (/ ((i1-1)*d1, i1 = 1, n1) /) 

do i3=1, n3 
	call sep_read (data)
	do i2=1,n2 
		xpt = abs((i2-1)*d2 - n2*d2/2)
		phi (:) = atan2( xpt, tim (:))
		data (:,i2) = cos(40*phi)**6 * data(:,i2)
	end do
	call sep_write (data)
end do

deallocate (tim, phi, data)
call exit (0)
end

