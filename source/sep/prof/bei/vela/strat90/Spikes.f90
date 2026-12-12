! Spikes n1=100  > out.H
!
!%
use sep

integer 				:: n1
real, dimension (:), allocatable	:: x

call sep_init ()
call from_par ("n1", n1, 100)
call to_history ("esize", 4)
call sep_close ()

allocate (x(n1)) ; x = 0.

x(int(.1*n1)) = 1.
x(int(.2*n1)) = -1.
x(int(.3*n1)) = 1.
x(int(.4*n1)) = -1.
x(int(.6*n1)) = -1.
x(int(.7*n1)) = 1.
x(int(.8*n1)) = -1.
x(int(.9*n1)) = 1.

call sep_write (x)

deallocate (x)
call exit (0)
end

