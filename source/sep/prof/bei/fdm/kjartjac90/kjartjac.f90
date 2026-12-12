program Kjartjac
  !  Migration in the (omega,x,z)-domain
  use sep
  use fdmig

  implicit none
  integer, parameter      :: nx = 48, nt = 64, nz = 64
  integer                 :: ix
  real, dimension (nt,nx) :: dat
  real, dimension (nz,nx) :: img

  call sep_init ()
  call to_history ("n1",nz)
  call to_history ("n2",nx)
  call to_history ("esize",4)
  call sep_close ()

  dat = 0.
  do ix= 1, 4				! Broadened impulse source
     dat(nt/3  ::nt/4,ix) = 5.-ix
     dat(nt/3+1::nt/4,ix) = 5.-ix
  end do
  
  img = 0.
  call migrate (.false., 1., 1., 1., 1., dat, img)
  call sep_write (img) 

  call exit (0)
end program Kjartjac


