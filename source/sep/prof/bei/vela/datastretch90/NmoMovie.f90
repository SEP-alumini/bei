program NmoMovie
  ! <in.H  NmoMovie vel=1.48 n3=7  > out.H
  !
  ! keyword NmoMovie
  ! JFC and Carol King
  !%
  use sep
  use nnnmo
  use mo_mod
  use interp

  implicit none
  integer                            :: n1, n2, n3, i3, i2, int, stat
  real                               :: o1,d1,o2,d2, vel, x, slow (1)
  real, dimension (:,:), allocatable :: zz, tt

  call sep_init ()
  call from_history (n1, n2)
  call from_history ("o1", o1) ; call from_history ("d1", d1)
  call from_history ("o2", o2) ; call from_history ("d2", d2)

  call from_par ("vel", vel, 1.44)
  call from_par ("int", int, 1)
  call from_par ("n3", n3, 7)
  call sep_close ()

  allocate (tt(n1,n2), zz(n1,n2))

  call sep_read (tt)

  call nnnmo_init (o1,o1,d1,n1)
  do i3= 1, n3 
     slow = (1./vel) * sqrt((i3-1.) / ( n3-1.))
     do i2= 1, n2 
        x = o2 + d2 * (i2-1)
        call nnnmo_step (.true.,int, lin_int, &
        hyper_time, unit_ampl, x * slow)
        stat = nnnmo_lop (.true.,.false., zz(:,i2), tt(:,i2))
     end do
     call sep_write (zz) 
  end do

  deallocate (tt, zz)
  call exit (0)
end program NmoMovie



