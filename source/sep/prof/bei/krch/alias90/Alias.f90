program Alias
  ! make alias figure
  !% alias figure 3.5inch*300dots/inch=1050
  use sep

  implicit none
  integer                            :: nx,nt,it0, it,ix
  real                               :: cycles
  real, dimension (:),   allocatable :: wave, data

  call sep_init ()
  call from_par ("n1", nt, 600)
  call from_par ("n2", nx, 24)
  call to_history ("esize",4)

  call from_par ("cycles", cycles, 10.)
  call sep_close ()

  allocate (data(nt), wave(nt))

  wave = (/ (sin(6.28*it*cycles/nt) * exp( - 3.*(it+1.)/nt), it = 1,nt) /)
  do ix = 1,nx 
     it0 = sqrt( (nt/3.)**2 + ((ix-3)*nt/30.)**2 )
     data(it0:) = wave(:1+nt-it0)
     data(:it0-1) = 0.
     call sep_write (data)
  end do

  deallocate (wave, data)
  call exit (0)
end program Alias
