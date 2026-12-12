program Wave
  !	Finite Difference wave movie
  use sep
  use fdmig

  integer                              :: nt,nx,nz, nw, nlam
  real                                 :: dx,dz,v
  real, dimension (:,:,:), allocatable :: p

  call sep_init ()
  call from_par ("n3",nt,12)
  call from_par ("n2",nx,48)
  call from_par ("n1",nz,96)
  call from_par ("nw",nw,4)
  call from_par ("nlam",nlam,4)
  call to_history ("esize",4)

  call from_par ("dx",dx,2.)
  call from_par ("dz",dz,1.)
  call from_par ("v",v,1.)
  call sep_close ()

  allocate (p(nz,nx,nt))
  call wavemovie (nw, nlam, dx,dz, v, p)
  call sep_write (p)

  deallocate (p)
  call exit (0)
end program Wave


