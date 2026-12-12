! Synthetic model to be migrated.
!	Syn n1=300 n2=200 vel=1.5 j2=1
!%
use sep

implicit none
integer 				:: n1, n2, j2, ls, le, i1, i2
real					:: o1,d1,o2,d2, d2od1
real, dimension (:,:), allocatable	:: zz

call sep_init ()
call from_par ("n1", n1, 300)
call from_par ("n2", n2, 200)

call from_par ("o1", o1, 0.) ; call from_par ("d1", d1, .01)
call from_par ("o2", o2, 0.) ; call from_par ("d2", d2, .04)

call from_par ("j2", j2, 1)
call to_history ("esize",4)
call sep_close ()

allocate (zz(n1,n2)) ; zz = 0.

! spikes to hyperbolas.
	
zz (2*n1/4, 1 + n2/3 	: j2 +     n2/3)	= -1.
zz (5*n1/6, 1 + n2/5 	: j2 +     n2/5)	=  1.
zz (1*n1/7, 1 + 9*n2/10 : j2 +  9*n2/10)	=  1.
	
ls = .33 * n2
le = .67 * n2

              d2od1 = (.5*n1)/n2
        i1  = d2od1
d2od1 = i1

do i2= ls, le					! dipping bed
	zz(int(.65*n1 + (i2-ls)*d2od1),  i2) = .3
end do

i1 = .3*n1
	 					! flat bed
zz(i1,:) = zz(i1,:) + .3

call sep_write (zz)

deallocate (zz)
call exit (0)
end




