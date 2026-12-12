program Oversamp
  ! make oversampled synthetic
  ! nearest neighbor interpolation.
  !
  ! < in.H Oversamp vel=1.5 n2=500 > out.H
  !
  !%
  use sep
  use int1
  use interp

  implicit none
  integer                          :: i1,i2,n1,n2, j2, it, stat
  real                             :: vel, o1,d1,o2,d2, x,z
  real, dimension (:), allocatable :: modl, data, t

  call sep_init ()
  call from_history (n1)
  call from_either  ("n2",n2)
  call from_history ("o1",o1) ;call from_history ("d1",d1)
  call from_history ("o2",o2) ;call from_history ("d2",d2)
  call from_par ("vel", vel, 1.5)
  call from_par ("j2",j2)
  d2 = d2/j2
  call to_history ("d2",d2)
  call sep_close()

  allocate (data(n1), modl(n1), t (n1))
  call sep_read (modl)
  do i2=1,n2    ; x = o2 +(i2-1)*d2
     data = 0.
     do i1=1,n1 ; z = o1 +(i1-1)*d1
	t (i1) = sqrt (z*z + (x/vel)**2)
     end do
     ! call int1_init (t, o1, d1, n1, lin_int, 2)
     call int1_init (t, o1, d1, n1, lin_int, n1, 2)
     stat = int1_lop (.true.,.true., data, modl)
     call sep_write (data)
  end do
  call int1_close ()

  deallocate (modl, data, t)
  call exit (0)
end program Oversamp





