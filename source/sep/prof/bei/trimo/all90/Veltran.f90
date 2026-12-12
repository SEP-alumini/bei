program Vel
  ! Velocity transform
  !
  ! < in.H Veltran adj=1 psun=1 antialias=1. > out.H
  !
  !	adj=1  is velocity analysis
  !	adj=0  is modeling.
  !	psun=1	use pseudo unitary scaling sqrt(x*s)
  !	psun=0	modeling.
  !%
  use sep
  use veltran

  implicit none
  integer                            :: nt, nx, ns, adj, inv, is, psun
  logical                            :: ladj, pul = .true.
  real, dimension (:,:), allocatable :: data, model
  real                               :: antialias, o1,d1, x0,dx, s0,ds, s02

  call sep_init ()
  call from_history (nt)
  call from_history ("nx", nx, 20)
  call from_history ("ns", ns, 20)
  call from_par ("adj", adj, 0) ; ladj = (adj /= 0)
  call from_par ("inv", inv, 0)
  call from_par ("psun", psun, 1)
  call from_par ("antialias", antialias, 1.)
  call from_either ("x0", x0)  ; call from_either ("dx", dx)
  call from_either ("s0", s0)  ; call from_either ("ds", ds)
  call from_history ("o1", o1) ; call from_history ("d1", d1)

  allocate (data (nt,nx), model (nt,ns))

  if (ladj) then
     call sep_read (data) ; model = 0.
     call to_history ("label2","slowness(sec/km)")
     call to_history ("n2",ns)
     call to_history ("o2",s0)
     call to_history ("d2",ds)
  else
     call sep_read (model) ; data = 0.
     call to_history ("label2","distance(km)")
     call to_history ("n2",nx)
     call to_history ("o2",x0)
     call to_history ("d2",dx) 
  end if
  call sep_close ()

  is = 1.5 + (1./1.5-s0)/ds;	s02 = s0 + ds*(is-1)
  call veltran_init (pul, x0, dx, nx, s0, ds, ns, d1, d1, nt, s02, antialias)
  ! call veltran_apply (ladj, model, data)
  call veltran_lop2 (ladj, model, data)
  call veltran_close ()

  if (ladj) then
     call sep_write (model)
  else
     call sep_write (data)
  end if

  deallocate (data, model)
  call exit (0)
end program Vel
