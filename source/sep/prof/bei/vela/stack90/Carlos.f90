! simple stack and its adjoint.
! nearest neighbor interpolation.
!
! < in.H Stack1 vel=1.5 adj=0 [n2=] > out.H
!
! adj=0 is modeling.
program Carlos
  use sep
  use imospray

  implicit none
  integer                          :: nt, nx, nv, adj, stat, pul, aal
  logical                          :: conj
  real, dimension (:), allocatable :: stack, gather
  real                             :: slow, vel, o1,d1,o2,d2, anti

  call sep_init ()
  call from_history (nt)

  call from_par ("adj", adj, 0) ; conj = (adj == 1)
  call from_history (conj,"n2",nx,20,nv,1)

  call from_history ("o1", o1) ; call from_history ("d1", d1)
  call from_history ("o2", o2) ; call from_history ("d2", d2)

  call from_par ("pul", pul, 1)
  call from_par ("vel", vel, 1.5) ; slow = 1./vel
  call from_par ("aal", aal, 0)
  call from_par ("antialias", anti, 0.)
  call sep_close ()

  allocate (gather(nt*nx), stack(nt))

  if (conj) then
     call sep_read (gather)
  else
     call sep_read (stack)
  end if

  ! call imospray_init (pul == 1,  aal + 1, slow, o2, d2, nx, o1, d1, nt)
  call imospray_init (slow, o2, d2, o1, d1, nt, nx)
  stat = imospray_lop (conj, .false., stack, gather)

  if (conj) then
     call sep_write (stack)
  else
     call sep_write (gather)
  end if

  deallocate (stack, gather)
  call exit (0)
end program Carlos





