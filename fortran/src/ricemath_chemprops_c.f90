module ricemath_chemprops_c
  use, intrinsic :: iso_c_binding
  implicit none
  private
  public :: rm_detail_c, rm_record_c, rm_chemprops_error_kind, rm_chemprops_error_kind_name, rm_chemprops_version
  public :: rm_chemprops_is_inchikey, rm_chemprops_is_inchikey_f32, rm_chemprops_cg_tc
  public :: rm_chemprops_cg_tc_f32, rm_chemprops_cg_pc, rm_chemprops_cg_pc_f32
  public :: rm_chemprops_cg_vc, rm_chemprops_cg_vc_f32, rm_chemprops_cg_tb
  public :: rm_chemprops_cg_tb_f32, rm_chemprops_cg_tm, rm_chemprops_cg_tm_f32
  public :: rm_chemprops_cg_omega, rm_chemprops_cg_omega_f32, rm_chemprops_rackett_volume
  public :: rm_chemprops_rackett_volume_f32, rm_chemprops_rackett_volume_ref, rm_chemprops_rackett_volume_ref_f32
  public :: rm_chemprops_costald_volume, rm_chemprops_costald_volume_f32, rm_chemprops_dippr_100
  public :: rm_chemprops_dippr_100_f32, rm_chemprops_dippr_101, rm_chemprops_dippr_101_f32
  public :: rm_chemprops_dippr_102, rm_chemprops_dippr_102_f32, rm_chemprops_dippr_104
  public :: rm_chemprops_dippr_104_f32, rm_chemprops_dippr_105, rm_chemprops_dippr_105_f32
  public :: rm_chemprops_dippr_106, rm_chemprops_dippr_106_f32, rm_chemprops_dippr_107
  public :: rm_chemprops_dippr_107_f32, rm_chemprops_group_sum, rm_chemprops_group_sum_f32
  public :: rm_chemprops_joback_tb, rm_chemprops_joback_tb_f32, rm_chemprops_joback_tm
  public :: rm_chemprops_joback_tm_f32, rm_chemprops_joback_tc, rm_chemprops_joback_tc_f32
  public :: rm_chemprops_joback_pc, rm_chemprops_joback_pc_f32, rm_chemprops_joback_vc
  public :: rm_chemprops_joback_vc_f32, rm_chemprops_joback_hf, rm_chemprops_joback_hf_f32
  public :: rm_chemprops_joback_gf, rm_chemprops_joback_gf_f32, rm_chemprops_joback_hvap
  public :: rm_chemprops_joback_hvap_f32, rm_chemprops_joback_hfus, rm_chemprops_joback_hfus_f32
  public :: rm_chemprops_joback_cp, rm_chemprops_joback_cp_f32, rm_chemprops_joback_viscosity
  public :: rm_chemprops_joback_viscosity_f32, rm_chemprops_lydersen_tc, rm_chemprops_lydersen_tc_f32
  public :: rm_chemprops_lydersen_pc, rm_chemprops_lydersen_pc_f32, rm_chemprops_lydersen_vc
  public :: rm_chemprops_lydersen_vc_f32, rm_chemprops_nasa7_cp_r, rm_chemprops_nasa7_cp_r_f32
  public :: rm_chemprops_nasa7_h_rt, rm_chemprops_nasa7_h_rt_f32, rm_chemprops_nasa7_s_r
  public :: rm_chemprops_nasa7_s_r_f32, rm_chemprops_nasa9_cp_r, rm_chemprops_nasa9_cp_r_f32
  public :: rm_chemprops_nasa9_h_rt, rm_chemprops_nasa9_h_rt_f32, rm_chemprops_nasa9_s_r
  public :: rm_chemprops_nasa9_s_r_f32, rm_chemprops_shomate_cp, rm_chemprops_shomate_cp_f32
  public :: rm_chemprops_shomate_enthalpy, rm_chemprops_shomate_enthalpy_f32, rm_chemprops_shomate_entropy
  public :: rm_chemprops_shomate_entropy_f32, rm_chemprops_letsou_stiel_viscosity, rm_chemprops_letsou_stiel_viscosity_f32
  public :: rm_chemprops_chapman_enskog_viscosity, rm_chemprops_chapman_enskog_viscosity_f32, &
      & rm_chemprops_sato_riedel_conductivity
  public :: rm_chemprops_sato_riedel_conductivity_f32, rm_chemprops_eucken_conductivity, rm_chemprops_eucken_conductivity_f32
  public :: rm_chemprops_eucken_modified_conductivity, rm_chemprops_eucken_modified_conductivity_f32, &
      & rm_chemprops_antoine_pressure
  public :: rm_chemprops_antoine_pressure_f32, rm_chemprops_antoine_temperature, rm_chemprops_antoine_temperature_f32
  public :: rm_chemprops_wagner_pressure, rm_chemprops_wagner_pressure_f32, rm_chemprops_wagner36_pressure
  public :: rm_chemprops_wagner36_pressure_f32, rm_chemprops_lee_kesler_pressure, rm_chemprops_lee_kesler_pressure_f32
  public :: rm_chemprops_ambrose_walton_pressure, rm_chemprops_ambrose_walton_pressure_f32, rm_chemprops_acentric_factor
  public :: rm_chemprops_acentric_factor_f32, rm_chemprops_lee_kesler_acentric, rm_chemprops_lee_kesler_acentric_f32
  public :: rm_chemprops_watson_enthalpy, rm_chemprops_watson_enthalpy_f32, rm_chemprops_pitzer_enthalpy
  public :: rm_chemprops_pitzer_enthalpy_f32, rm_chemprops_riedel_enthalpy, rm_chemprops_riedel_enthalpy_f32
  public :: rm_chemprops_chen_enthalpy, rm_chemprops_chen_enthalpy_f32, rm_chemprops_parse_record
  public :: rm_chemprops_parse_record_f32, rm_chemprops_record_eval, rm_chemprops_record_eval_f32
  type, bind(C) :: rm_detail_c
    integer(c_int32_t) :: code
    integer(c_int32_t) :: set
    integer(c_int64_t) :: expected
    integer(c_int64_t) :: found
    integer(c_int64_t) :: index
    real(c_double) :: expected_value
    real(c_double) :: found_value
    character(kind=c_char) :: field(32)
    character(kind=c_char) :: reason(128)
  end type rm_detail_c
  type, bind(C) :: rm_record_c
    integer(c_int32_t) :: present
    integer(c_int32_t) :: form
    integer(c_int64_t) :: count
    real(c_double) :: tmin
    real(c_double) :: tmax
    real(c_double) :: coefficients(8)
  end type rm_record_c
  public :: rm_chemprops_wagner_temperature
  public :: rm_chemprops_wagner_temperature_f32
  public :: rm_chemprops_wagner36_temperature
  public :: rm_chemprops_wagner36_temperature_f32
  public :: rm_chemprops_dippr_100_temperature
  public :: rm_chemprops_dippr_100_temperature_f32
  public :: rm_chemprops_dippr_101_temperature
  public :: rm_chemprops_dippr_101_temperature_f32
  public :: rm_chemprops_dippr_102_temperature
  public :: rm_chemprops_dippr_102_temperature_f32
  public :: rm_chemprops_dippr_104_temperature
  public :: rm_chemprops_dippr_104_temperature_f32
  public :: rm_chemprops_dippr_105_temperature
  public :: rm_chemprops_dippr_105_temperature_f32
  public :: rm_chemprops_dippr_106_temperature
  public :: rm_chemprops_dippr_106_temperature_f32
  public :: rm_chemprops_dippr_107_temperature
  public :: rm_chemprops_dippr_107_temperature_f32
  public :: rm_chemprops_kay_tc
  public :: rm_chemprops_kay_tc_f32
  public :: rm_chemprops_kay_pc
  public :: rm_chemprops_kay_pc_f32
  public :: rm_chemprops_kay_omega
  public :: rm_chemprops_kay_omega_f32
  public :: rm_chemprops_lorentz_sigma
  public :: rm_chemprops_lorentz_sigma_f32
  public :: rm_chemprops_berthelot_epsilon
  public :: rm_chemprops_berthelot_epsilon_f32
  interface
    function rm_chemprops_error_kind(code) bind(C, name='rm_chemprops_error_kind') result(r)
      import :: c_int32_t
      integer(c_int32_t), value :: code
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_error_kind_name(code) bind(C, name='rm_chemprops_error_kind_name') result(r)
      import :: c_int32_t, c_ptr
      integer(c_int32_t), value :: code
      type(c_ptr) :: r
    end function
    function rm_chemprops_version() bind(C, name='rm_chemprops_version') result(r)
      import :: c_ptr
      type(c_ptr) :: r
    end function
    function rm_chemprops_is_inchikey(key, key_len, out, detail) bind(C, name='rm_chemprops_is_inchikey') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      character(kind=c_char), intent(in) :: key(*)
      integer(c_size_t), value :: key_len
      integer(c_int32_t), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_is_inchikey_f32(key, key_len, out, detail) bind(C, name='rm_chemprops_is_inchikey_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      character(kind=c_char), intent(in) :: key(*)
      integer(c_size_t), value :: key_len
      integer(c_int32_t), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_cg_tc(sum, out, detail) bind(C, name='rm_chemprops_cg_tc') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), value :: sum
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_cg_tc_f32(sum, out, detail) bind(C, name='rm_chemprops_cg_tc_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), value :: sum
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_cg_pc(sum, out, detail) bind(C, name='rm_chemprops_cg_pc') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), value :: sum
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_cg_pc_f32(sum, out, detail) bind(C, name='rm_chemprops_cg_pc_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), value :: sum
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_cg_vc(sum, out, detail) bind(C, name='rm_chemprops_cg_vc') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), value :: sum
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_cg_vc_f32(sum, out, detail) bind(C, name='rm_chemprops_cg_vc_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), value :: sum
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_cg_tb(sum, out, detail) bind(C, name='rm_chemprops_cg_tb') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), value :: sum
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_cg_tb_f32(sum, out, detail) bind(C, name='rm_chemprops_cg_tb_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), value :: sum
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_cg_tm(sum, out, detail) bind(C, name='rm_chemprops_cg_tm') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), value :: sum
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_cg_tm_f32(sum, out, detail) bind(C, name='rm_chemprops_cg_tm_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), value :: sum
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_cg_omega(sum, out, detail) bind(C, name='rm_chemprops_cg_omega') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), value :: sum
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_cg_omega_f32(sum, out, detail) bind(C, name='rm_chemprops_cg_omega_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), value :: sum
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_rackett_volume(tc, pc, zra, t, out, detail) bind(C, name='rm_chemprops_rackett_volume') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), value :: tc
      real(c_double), value :: pc
      real(c_double), value :: zra
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_rackett_volume_f32(tc, pc, zra, t, out, detail) bind(C, &
      & name='rm_chemprops_rackett_volume_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), value :: tc
      real(c_float), value :: pc
      real(c_float), value :: zra
      real(c_float), value :: t
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_rackett_volume_ref(tc, zra, t_ref, v_ref, t, out, detail) bind(C, &
      & name='rm_chemprops_rackett_volume_ref') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), value :: tc
      real(c_double), value :: zra
      real(c_double), value :: t_ref
      real(c_double), value :: v_ref
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_rackett_volume_ref_f32(tc, zra, t_ref, v_ref, t, out, detail) bind(C, &
      & name='rm_chemprops_rackett_volume_ref_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), value :: tc
      real(c_float), value :: zra
      real(c_float), value :: t_ref
      real(c_float), value :: v_ref
      real(c_float), value :: t
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_costald_volume(tc, v_star, omega, t, out, detail) bind(C, &
      & name='rm_chemprops_costald_volume') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), value :: tc
      real(c_double), value :: v_star
      real(c_double), value :: omega
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_costald_volume_f32(tc, v_star, omega, t, out, detail) bind(C, &
      & name='rm_chemprops_costald_volume_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), value :: tc
      real(c_float), value :: v_star
      real(c_float), value :: omega
      real(c_float), value :: t
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_dippr_100(c, t, out, detail) bind(C, name='rm_chemprops_dippr_100') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), intent(in) :: c(*)
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_dippr_100_f32(c, t, out, detail) bind(C, name='rm_chemprops_dippr_100_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), intent(in) :: c(*)
      real(c_float), value :: t
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_dippr_101(c, t, out, detail) bind(C, name='rm_chemprops_dippr_101') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), intent(in) :: c(*)
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_dippr_101_f32(c, t, out, detail) bind(C, name='rm_chemprops_dippr_101_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), intent(in) :: c(*)
      real(c_float), value :: t
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_dippr_102(c, t, out, detail) bind(C, name='rm_chemprops_dippr_102') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), intent(in) :: c(*)
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_dippr_102_f32(c, t, out, detail) bind(C, name='rm_chemprops_dippr_102_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), intent(in) :: c(*)
      real(c_float), value :: t
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_dippr_104(c, t, out, detail) bind(C, name='rm_chemprops_dippr_104') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), intent(in) :: c(*)
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_dippr_104_f32(c, t, out, detail) bind(C, name='rm_chemprops_dippr_104_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), intent(in) :: c(*)
      real(c_float), value :: t
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_dippr_105(c, t, out, detail) bind(C, name='rm_chemprops_dippr_105') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), intent(in) :: c(*)
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_dippr_105_f32(c, t, out, detail) bind(C, name='rm_chemprops_dippr_105_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), intent(in) :: c(*)
      real(c_float), value :: t
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_dippr_106(c, tc, t, out, detail) bind(C, name='rm_chemprops_dippr_106') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), intent(in) :: c(*)
      real(c_double), value :: tc
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_dippr_106_f32(c, tc, t, out, detail) bind(C, name='rm_chemprops_dippr_106_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), intent(in) :: c(*)
      real(c_float), value :: tc
      real(c_float), value :: t
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_dippr_107(c, t, out, detail) bind(C, name='rm_chemprops_dippr_107') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), intent(in) :: c(*)
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_dippr_107_f32(c, t, out, detail) bind(C, name='rm_chemprops_dippr_107_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), intent(in) :: c(*)
      real(c_float), value :: t
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_group_sum(counts, counts_len, values, values_len, out, detail) bind(C, &
      & name='rm_chemprops_group_sum') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), intent(in) :: counts(*)
      integer(c_size_t), value :: counts_len
      real(c_double), intent(in) :: values(*)
      integer(c_size_t), value :: values_len
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_group_sum_f32(counts, counts_len, values, values_len, out, detail) bind(C, &
      & name='rm_chemprops_group_sum_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), intent(in) :: counts(*)
      integer(c_size_t), value :: counts_len
      real(c_float), intent(in) :: values(*)
      integer(c_size_t), value :: values_len
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_joback_tb(sum, out, detail) bind(C, name='rm_chemprops_joback_tb') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), value :: sum
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_joback_tb_f32(sum, out, detail) bind(C, name='rm_chemprops_joback_tb_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), value :: sum
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_joback_tm(sum, out, detail) bind(C, name='rm_chemprops_joback_tm') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), value :: sum
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_joback_tm_f32(sum, out, detail) bind(C, name='rm_chemprops_joback_tm_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), value :: sum
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_joback_tc(tb, sum, out, detail) bind(C, name='rm_chemprops_joback_tc') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), value :: tb
      real(c_double), value :: sum
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_joback_tc_f32(tb, sum, out, detail) bind(C, name='rm_chemprops_joback_tc_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), value :: tb
      real(c_float), value :: sum
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_joback_pc(atoms, sum, out, detail) bind(C, name='rm_chemprops_joback_pc') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), value :: atoms
      real(c_double), value :: sum
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_joback_pc_f32(atoms, sum, out, detail) bind(C, name='rm_chemprops_joback_pc_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), value :: atoms
      real(c_float), value :: sum
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_joback_vc(sum, out, detail) bind(C, name='rm_chemprops_joback_vc') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), value :: sum
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_joback_vc_f32(sum, out, detail) bind(C, name='rm_chemprops_joback_vc_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), value :: sum
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_joback_hf(sum, out, detail) bind(C, name='rm_chemprops_joback_hf') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), value :: sum
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_joback_hf_f32(sum, out, detail) bind(C, name='rm_chemprops_joback_hf_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), value :: sum
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_joback_gf(sum, out, detail) bind(C, name='rm_chemprops_joback_gf') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), value :: sum
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_joback_gf_f32(sum, out, detail) bind(C, name='rm_chemprops_joback_gf_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), value :: sum
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_joback_hvap(sum, out, detail) bind(C, name='rm_chemprops_joback_hvap') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), value :: sum
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_joback_hvap_f32(sum, out, detail) bind(C, name='rm_chemprops_joback_hvap_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), value :: sum
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_joback_hfus(sum, out, detail) bind(C, name='rm_chemprops_joback_hfus') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), value :: sum
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_joback_hfus_f32(sum, out, detail) bind(C, name='rm_chemprops_joback_hfus_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), value :: sum
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_joback_cp(sums, t, out, detail) bind(C, name='rm_chemprops_joback_cp') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), intent(in) :: sums(*)
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_joback_cp_f32(sums, t, out, detail) bind(C, name='rm_chemprops_joback_cp_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), intent(in) :: sums(*)
      real(c_float), value :: t
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_joback_viscosity(mw, sums, t, out, detail) bind(C, name='rm_chemprops_joback_viscosity') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), value :: mw
      real(c_double), intent(in) :: sums(*)
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_joback_viscosity_f32(mw, sums, t, out, detail) bind(C, &
      & name='rm_chemprops_joback_viscosity_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), value :: mw
      real(c_float), intent(in) :: sums(*)
      real(c_float), value :: t
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_lydersen_tc(tb, sum, out, detail) bind(C, name='rm_chemprops_lydersen_tc') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), value :: tb
      real(c_double), value :: sum
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_lydersen_tc_f32(tb, sum, out, detail) bind(C, name='rm_chemprops_lydersen_tc_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), value :: tb
      real(c_float), value :: sum
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_lydersen_pc(mw, sum, out, detail) bind(C, name='rm_chemprops_lydersen_pc') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), value :: mw
      real(c_double), value :: sum
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_lydersen_pc_f32(mw, sum, out, detail) bind(C, name='rm_chemprops_lydersen_pc_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), value :: mw
      real(c_float), value :: sum
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_lydersen_vc(sum, out, detail) bind(C, name='rm_chemprops_lydersen_vc') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), value :: sum
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_lydersen_vc_f32(sum, out, detail) bind(C, name='rm_chemprops_lydersen_vc_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), value :: sum
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_nasa7_cp_r(a, t, out, detail) bind(C, name='rm_chemprops_nasa7_cp_r') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), intent(in) :: a(*)
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_nasa7_cp_r_f32(a, t, out, detail) bind(C, name='rm_chemprops_nasa7_cp_r_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), intent(in) :: a(*)
      real(c_float), value :: t
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_nasa7_h_rt(a, t, out, detail) bind(C, name='rm_chemprops_nasa7_h_rt') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), intent(in) :: a(*)
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_nasa7_h_rt_f32(a, t, out, detail) bind(C, name='rm_chemprops_nasa7_h_rt_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), intent(in) :: a(*)
      real(c_float), value :: t
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_nasa7_s_r(a, t, out, detail) bind(C, name='rm_chemprops_nasa7_s_r') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), intent(in) :: a(*)
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_nasa7_s_r_f32(a, t, out, detail) bind(C, name='rm_chemprops_nasa7_s_r_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), intent(in) :: a(*)
      real(c_float), value :: t
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_nasa9_cp_r(a, t, out, detail) bind(C, name='rm_chemprops_nasa9_cp_r') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), intent(in) :: a(*)
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_nasa9_cp_r_f32(a, t, out, detail) bind(C, name='rm_chemprops_nasa9_cp_r_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), intent(in) :: a(*)
      real(c_float), value :: t
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_nasa9_h_rt(a, t, out, detail) bind(C, name='rm_chemprops_nasa9_h_rt') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), intent(in) :: a(*)
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_nasa9_h_rt_f32(a, t, out, detail) bind(C, name='rm_chemprops_nasa9_h_rt_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), intent(in) :: a(*)
      real(c_float), value :: t
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_nasa9_s_r(a, t, out, detail) bind(C, name='rm_chemprops_nasa9_s_r') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), intent(in) :: a(*)
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_nasa9_s_r_f32(a, t, out, detail) bind(C, name='rm_chemprops_nasa9_s_r_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), intent(in) :: a(*)
      real(c_float), value :: t
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_shomate_cp(c, t, out, detail) bind(C, name='rm_chemprops_shomate_cp') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), intent(in) :: c(*)
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_shomate_cp_f32(c, t, out, detail) bind(C, name='rm_chemprops_shomate_cp_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), intent(in) :: c(*)
      real(c_float), value :: t
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_shomate_enthalpy(c, t, out, detail) bind(C, name='rm_chemprops_shomate_enthalpy') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), intent(in) :: c(*)
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_shomate_enthalpy_f32(c, t, out, detail) bind(C, name='rm_chemprops_shomate_enthalpy_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), intent(in) :: c(*)
      real(c_float), value :: t
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_shomate_entropy(c, t, out, detail) bind(C, name='rm_chemprops_shomate_entropy') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), intent(in) :: c(*)
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_shomate_entropy_f32(c, t, out, detail) bind(C, name='rm_chemprops_shomate_entropy_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), intent(in) :: c(*)
      real(c_float), value :: t
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_letsou_stiel_viscosity(tc, pc, omega, mw, t, out, detail) bind(C, &
      & name='rm_chemprops_letsou_stiel_viscosity') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), value :: tc
      real(c_double), value :: pc
      real(c_double), value :: omega
      real(c_double), value :: mw
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_letsou_stiel_viscosity_f32(tc, pc, omega, mw, t, out, detail) bind(C, &
      & name='rm_chemprops_letsou_stiel_viscosity_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), value :: tc
      real(c_float), value :: pc
      real(c_float), value :: omega
      real(c_float), value :: mw
      real(c_float), value :: t
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_chapman_enskog_viscosity(mw, sigma, eps_k, t, out, detail) bind(C, &
      & name='rm_chemprops_chapman_enskog_viscosity') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), value :: mw
      real(c_double), value :: sigma
      real(c_double), value :: eps_k
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_chapman_enskog_viscosity_f32(mw, sigma, eps_k, t, out, detail) bind(C, &
      & name='rm_chemprops_chapman_enskog_viscosity_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), value :: mw
      real(c_float), value :: sigma
      real(c_float), value :: eps_k
      real(c_float), value :: t
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_sato_riedel_conductivity(tc, tb, mw, t, out, detail) bind(C, &
      & name='rm_chemprops_sato_riedel_conductivity') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), value :: tc
      real(c_double), value :: tb
      real(c_double), value :: mw
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_sato_riedel_conductivity_f32(tc, tb, mw, t, out, detail) bind(C, &
      & name='rm_chemprops_sato_riedel_conductivity_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), value :: tc
      real(c_float), value :: tb
      real(c_float), value :: mw
      real(c_float), value :: t
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_eucken_conductivity(mw, cv, eta, out, detail) bind(C, &
      & name='rm_chemprops_eucken_conductivity') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), value :: mw
      real(c_double), value :: cv
      real(c_double), value :: eta
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_eucken_conductivity_f32(mw, cv, eta, out, detail) bind(C, &
      & name='rm_chemprops_eucken_conductivity_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), value :: mw
      real(c_float), value :: cv
      real(c_float), value :: eta
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_eucken_modified_conductivity(mw, cv, eta, out, detail) bind(C, &
      & name='rm_chemprops_eucken_modified_conductivity') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), value :: mw
      real(c_double), value :: cv
      real(c_double), value :: eta
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_eucken_modified_conductivity_f32(mw, cv, eta, out, detail) bind(C, &
      & name='rm_chemprops_eucken_modified_conductivity_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), value :: mw
      real(c_float), value :: cv
      real(c_float), value :: eta
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_antoine_pressure(a, b, c, t, out, detail) bind(C, name='rm_chemprops_antoine_pressure') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), value :: a
      real(c_double), value :: b
      real(c_double), value :: c
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_antoine_pressure_f32(a, b, c, t, out, detail) bind(C, &
      & name='rm_chemprops_antoine_pressure_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), value :: a
      real(c_float), value :: b
      real(c_float), value :: c
      real(c_float), value :: t
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_antoine_temperature(a, b, c, p, out, detail) bind(C, &
      & name='rm_chemprops_antoine_temperature') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), value :: a
      real(c_double), value :: b
      real(c_double), value :: c
      real(c_double), value :: p
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_antoine_temperature_f32(a, b, c, p, out, detail) bind(C, &
      & name='rm_chemprops_antoine_temperature_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), value :: a
      real(c_float), value :: b
      real(c_float), value :: c
      real(c_float), value :: p
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_wagner_pressure(coef, tc, pc, t, out, detail) bind(C, &
      & name='rm_chemprops_wagner_pressure') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), intent(in) :: coef(*)
      real(c_double), value :: tc
      real(c_double), value :: pc
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_wagner_pressure_f32(coef, tc, pc, t, out, detail) bind(C, &
      & name='rm_chemprops_wagner_pressure_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), intent(in) :: coef(*)
      real(c_float), value :: tc
      real(c_float), value :: pc
      real(c_float), value :: t
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_wagner36_pressure(coef, tc, pc, t, out, detail) bind(C, &
      & name='rm_chemprops_wagner36_pressure') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), intent(in) :: coef(*)
      real(c_double), value :: tc
      real(c_double), value :: pc
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_wagner36_pressure_f32(coef, tc, pc, t, out, detail) bind(C, &
      & name='rm_chemprops_wagner36_pressure_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), intent(in) :: coef(*)
      real(c_float), value :: tc
      real(c_float), value :: pc
      real(c_float), value :: t
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_lee_kesler_pressure(tc, pc, omega, t, out, detail) bind(C, &
      & name='rm_chemprops_lee_kesler_pressure') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), value :: tc
      real(c_double), value :: pc
      real(c_double), value :: omega
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_lee_kesler_pressure_f32(tc, pc, omega, t, out, detail) bind(C, &
      & name='rm_chemprops_lee_kesler_pressure_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), value :: tc
      real(c_float), value :: pc
      real(c_float), value :: omega
      real(c_float), value :: t
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_ambrose_walton_pressure(tc, pc, omega, t, out, detail) bind(C, &
      & name='rm_chemprops_ambrose_walton_pressure') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), value :: tc
      real(c_double), value :: pc
      real(c_double), value :: omega
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_ambrose_walton_pressure_f32(tc, pc, omega, t, out, detail) bind(C, &
      & name='rm_chemprops_ambrose_walton_pressure_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), value :: tc
      real(c_float), value :: pc
      real(c_float), value :: omega
      real(c_float), value :: t
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_acentric_factor(pc, psat, out, detail) bind(C, name='rm_chemprops_acentric_factor') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), value :: pc
      real(c_double), value :: psat
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_acentric_factor_f32(pc, psat, out, detail) bind(C, &
      & name='rm_chemprops_acentric_factor_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), value :: pc
      real(c_float), value :: psat
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_lee_kesler_acentric(tc, pc, tb, out, detail) bind(C, &
      & name='rm_chemprops_lee_kesler_acentric') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), value :: tc
      real(c_double), value :: pc
      real(c_double), value :: tb
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_lee_kesler_acentric_f32(tc, pc, tb, out, detail) bind(C, &
      & name='rm_chemprops_lee_kesler_acentric_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), value :: tc
      real(c_float), value :: pc
      real(c_float), value :: tb
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_watson_enthalpy(tc, t_ref, h_ref, n, t, out, detail) bind(C, &
      & name='rm_chemprops_watson_enthalpy') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), value :: tc
      real(c_double), value :: t_ref
      real(c_double), value :: h_ref
      real(c_double), value :: n
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_watson_enthalpy_f32(tc, t_ref, h_ref, n, t, out, detail) bind(C, &
      & name='rm_chemprops_watson_enthalpy_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), value :: tc
      real(c_float), value :: t_ref
      real(c_float), value :: h_ref
      real(c_float), value :: n
      real(c_float), value :: t
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_pitzer_enthalpy(tc, omega, t, out, detail) bind(C, name='rm_chemprops_pitzer_enthalpy') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), value :: tc
      real(c_double), value :: omega
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_pitzer_enthalpy_f32(tc, omega, t, out, detail) bind(C, &
      & name='rm_chemprops_pitzer_enthalpy_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), value :: tc
      real(c_float), value :: omega
      real(c_float), value :: t
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_riedel_enthalpy(tc, pc, tb, out, detail) bind(C, name='rm_chemprops_riedel_enthalpy') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), value :: tc
      real(c_double), value :: pc
      real(c_double), value :: tb
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_riedel_enthalpy_f32(tc, pc, tb, out, detail) bind(C, &
      & name='rm_chemprops_riedel_enthalpy_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), value :: tc
      real(c_float), value :: pc
      real(c_float), value :: tb
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_chen_enthalpy(tc, pc, tb, out, detail) bind(C, name='rm_chemprops_chen_enthalpy') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_double), value :: tc
      real(c_double), value :: pc
      real(c_double), value :: tb
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_chen_enthalpy_f32(tc, pc, tb, out, detail) bind(C, name='rm_chemprops_chen_enthalpy_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      real(c_float), value :: tc
      real(c_float), value :: pc
      real(c_float), value :: tb
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_parse_record(line, line_len, out, detail) bind(C, name='rm_chemprops_parse_record') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      character(kind=c_char), intent(in) :: line(*)
      integer(c_size_t), value :: line_len
      type(rm_record_c), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_parse_record_f32(line, line_len, out, detail) bind(C, &
      & name='rm_chemprops_parse_record_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      character(kind=c_char), intent(in) :: line(*)
      integer(c_size_t), value :: line_len
      type(rm_record_c), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_record_eval(record, t, out, detail) bind(C, name='rm_chemprops_record_eval') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      type(rm_record_c), intent(in) :: record
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_record_eval_f32(record, t, out, detail) bind(C, name='rm_chemprops_record_eval_f32') result(r)
      import :: c_int32_t, c_size_t, c_double, c_float, c_char, rm_detail_c, rm_record_c
      type(rm_record_c), intent(in) :: record
      real(c_float), value :: t
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_wagner_temperature( &
      coef, tc, pc, p, t_lo, t_hi, out, detail) &
      bind(C, name='rm_chemprops_wagner_temperature') result(r)
      import :: c_int32_t, c_size_t, c_double, rm_detail_c
      real(c_double), intent(in) :: coef(*)
      real(c_double), value :: tc
      real(c_double), value :: pc
      real(c_double), value :: p
      real(c_double), value :: t_lo
      real(c_double), value :: t_hi
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_wagner_temperature_f32( &
      coef, tc, pc, p, t_lo, t_hi, out, detail) &
      bind(C, name='rm_chemprops_wagner_temperature_f32') result(r)
      import :: c_int32_t, c_size_t, c_float, rm_detail_c
      real(c_float), intent(in) :: coef(*)
      real(c_float), value :: tc
      real(c_float), value :: pc
      real(c_float), value :: p
      real(c_float), value :: t_lo
      real(c_float), value :: t_hi
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_wagner36_temperature( &
      coef, tc, pc, p, t_lo, t_hi, out, detail) &
      bind(C, name='rm_chemprops_wagner36_temperature') result(r)
      import :: c_int32_t, c_size_t, c_double, rm_detail_c
      real(c_double), intent(in) :: coef(*)
      real(c_double), value :: tc
      real(c_double), value :: pc
      real(c_double), value :: p
      real(c_double), value :: t_lo
      real(c_double), value :: t_hi
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_wagner36_temperature_f32( &
      coef, tc, pc, p, t_lo, t_hi, out, detail) &
      bind(C, name='rm_chemprops_wagner36_temperature_f32') result(r)
      import :: c_int32_t, c_size_t, c_float, rm_detail_c
      real(c_float), intent(in) :: coef(*)
      real(c_float), value :: tc
      real(c_float), value :: pc
      real(c_float), value :: p
      real(c_float), value :: t_lo
      real(c_float), value :: t_hi
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_dippr_100_temperature( &
      c, y, t_lo, t_hi, out, detail) &
      bind(C, name='rm_chemprops_dippr_100_temperature') result(r)
      import :: c_int32_t, c_size_t, c_double, rm_detail_c
      real(c_double), intent(in) :: c(*)
      real(c_double), value :: y
      real(c_double), value :: t_lo
      real(c_double), value :: t_hi
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_dippr_100_temperature_f32( &
      c, y, t_lo, t_hi, out, detail) &
      bind(C, name='rm_chemprops_dippr_100_temperature_f32') result(r)
      import :: c_int32_t, c_size_t, c_float, rm_detail_c
      real(c_float), intent(in) :: c(*)
      real(c_float), value :: y
      real(c_float), value :: t_lo
      real(c_float), value :: t_hi
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_dippr_101_temperature( &
      c, y, t_lo, t_hi, out, detail) &
      bind(C, name='rm_chemprops_dippr_101_temperature') result(r)
      import :: c_int32_t, c_size_t, c_double, rm_detail_c
      real(c_double), intent(in) :: c(*)
      real(c_double), value :: y
      real(c_double), value :: t_lo
      real(c_double), value :: t_hi
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_dippr_101_temperature_f32( &
      c, y, t_lo, t_hi, out, detail) &
      bind(C, name='rm_chemprops_dippr_101_temperature_f32') result(r)
      import :: c_int32_t, c_size_t, c_float, rm_detail_c
      real(c_float), intent(in) :: c(*)
      real(c_float), value :: y
      real(c_float), value :: t_lo
      real(c_float), value :: t_hi
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_dippr_102_temperature( &
      c, y, t_lo, t_hi, out, detail) &
      bind(C, name='rm_chemprops_dippr_102_temperature') result(r)
      import :: c_int32_t, c_size_t, c_double, rm_detail_c
      real(c_double), intent(in) :: c(*)
      real(c_double), value :: y
      real(c_double), value :: t_lo
      real(c_double), value :: t_hi
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_dippr_102_temperature_f32( &
      c, y, t_lo, t_hi, out, detail) &
      bind(C, name='rm_chemprops_dippr_102_temperature_f32') result(r)
      import :: c_int32_t, c_size_t, c_float, rm_detail_c
      real(c_float), intent(in) :: c(*)
      real(c_float), value :: y
      real(c_float), value :: t_lo
      real(c_float), value :: t_hi
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_dippr_104_temperature( &
      c, y, t_lo, t_hi, out, detail) &
      bind(C, name='rm_chemprops_dippr_104_temperature') result(r)
      import :: c_int32_t, c_size_t, c_double, rm_detail_c
      real(c_double), intent(in) :: c(*)
      real(c_double), value :: y
      real(c_double), value :: t_lo
      real(c_double), value :: t_hi
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_dippr_104_temperature_f32( &
      c, y, t_lo, t_hi, out, detail) &
      bind(C, name='rm_chemprops_dippr_104_temperature_f32') result(r)
      import :: c_int32_t, c_size_t, c_float, rm_detail_c
      real(c_float), intent(in) :: c(*)
      real(c_float), value :: y
      real(c_float), value :: t_lo
      real(c_float), value :: t_hi
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_dippr_105_temperature( &
      c, y, t_lo, t_hi, out, detail) &
      bind(C, name='rm_chemprops_dippr_105_temperature') result(r)
      import :: c_int32_t, c_size_t, c_double, rm_detail_c
      real(c_double), intent(in) :: c(*)
      real(c_double), value :: y
      real(c_double), value :: t_lo
      real(c_double), value :: t_hi
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_dippr_105_temperature_f32( &
      c, y, t_lo, t_hi, out, detail) &
      bind(C, name='rm_chemprops_dippr_105_temperature_f32') result(r)
      import :: c_int32_t, c_size_t, c_float, rm_detail_c
      real(c_float), intent(in) :: c(*)
      real(c_float), value :: y
      real(c_float), value :: t_lo
      real(c_float), value :: t_hi
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_dippr_106_temperature( &
      c, tc, y, t_lo, t_hi, out, detail) &
      bind(C, name='rm_chemprops_dippr_106_temperature') result(r)
      import :: c_int32_t, c_size_t, c_double, rm_detail_c
      real(c_double), intent(in) :: c(*)
      real(c_double), value :: tc
      real(c_double), value :: y
      real(c_double), value :: t_lo
      real(c_double), value :: t_hi
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_dippr_106_temperature_f32( &
      c, tc, y, t_lo, t_hi, out, detail) &
      bind(C, name='rm_chemprops_dippr_106_temperature_f32') result(r)
      import :: c_int32_t, c_size_t, c_float, rm_detail_c
      real(c_float), intent(in) :: c(*)
      real(c_float), value :: tc
      real(c_float), value :: y
      real(c_float), value :: t_lo
      real(c_float), value :: t_hi
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_dippr_107_temperature( &
      c, y, t_lo, t_hi, out, detail) &
      bind(C, name='rm_chemprops_dippr_107_temperature') result(r)
      import :: c_int32_t, c_size_t, c_double, rm_detail_c
      real(c_double), intent(in) :: c(*)
      real(c_double), value :: y
      real(c_double), value :: t_lo
      real(c_double), value :: t_hi
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_dippr_107_temperature_f32( &
      c, y, t_lo, t_hi, out, detail) &
      bind(C, name='rm_chemprops_dippr_107_temperature_f32') result(r)
      import :: c_int32_t, c_size_t, c_float, rm_detail_c
      real(c_float), intent(in) :: c(*)
      real(c_float), value :: y
      real(c_float), value :: t_lo
      real(c_float), value :: t_hi
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_kay_tc( &
      x, x_len, tc, tc_len, out, detail) &
      bind(C, name='rm_chemprops_kay_tc') result(r)
      import :: c_int32_t, c_size_t, c_double, rm_detail_c
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), intent(in) :: tc(*)
      integer(c_size_t), value :: tc_len
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_kay_tc_f32( &
      x, x_len, tc, tc_len, out, detail) &
      bind(C, name='rm_chemprops_kay_tc_f32') result(r)
      import :: c_int32_t, c_size_t, c_float, rm_detail_c
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), intent(in) :: tc(*)
      integer(c_size_t), value :: tc_len
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_kay_pc( &
      x, x_len, pc, pc_len, out, detail) &
      bind(C, name='rm_chemprops_kay_pc') result(r)
      import :: c_int32_t, c_size_t, c_double, rm_detail_c
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), intent(in) :: pc(*)
      integer(c_size_t), value :: pc_len
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_kay_pc_f32( &
      x, x_len, pc, pc_len, out, detail) &
      bind(C, name='rm_chemprops_kay_pc_f32') result(r)
      import :: c_int32_t, c_size_t, c_float, rm_detail_c
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), intent(in) :: pc(*)
      integer(c_size_t), value :: pc_len
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_kay_omega( &
      x, x_len, omega, omega_len, out, detail) &
      bind(C, name='rm_chemprops_kay_omega') result(r)
      import :: c_int32_t, c_size_t, c_double, rm_detail_c
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), intent(in) :: omega(*)
      integer(c_size_t), value :: omega_len
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_kay_omega_f32( &
      x, x_len, omega, omega_len, out, detail) &
      bind(C, name='rm_chemprops_kay_omega_f32') result(r)
      import :: c_int32_t, c_size_t, c_float, rm_detail_c
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), intent(in) :: omega(*)
      integer(c_size_t), value :: omega_len
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_lorentz_sigma( &
      sigma_i, sigma_j, out, detail) &
      bind(C, name='rm_chemprops_lorentz_sigma') result(r)
      import :: c_int32_t, c_size_t, c_double, rm_detail_c
      real(c_double), value :: sigma_i
      real(c_double), value :: sigma_j
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_lorentz_sigma_f32( &
      sigma_i, sigma_j, out, detail) &
      bind(C, name='rm_chemprops_lorentz_sigma_f32') result(r)
      import :: c_int32_t, c_size_t, c_float, rm_detail_c
      real(c_float), value :: sigma_i
      real(c_float), value :: sigma_j
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_berthelot_epsilon( &
      eps_i, eps_j, k_ij, out, detail) &
      bind(C, name='rm_chemprops_berthelot_epsilon') result(r)
      import :: c_int32_t, c_size_t, c_double, rm_detail_c
      real(c_double), value :: eps_i
      real(c_double), value :: eps_j
      real(c_double), value :: k_ij
      real(c_double), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_chemprops_berthelot_epsilon_f32( &
      eps_i, eps_j, k_ij, out, detail) &
      bind(C, name='rm_chemprops_berthelot_epsilon_f32') result(r)
      import :: c_int32_t, c_size_t, c_float, rm_detail_c
      real(c_float), value :: eps_i
      real(c_float), value :: eps_j
      real(c_float), value :: k_ij
      real(c_float), intent(out) :: out
      type(rm_detail_c), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
  end interface
end module ricemath_chemprops_c
