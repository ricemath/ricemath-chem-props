      *> Replays every row of the native fixture results through the C library, with CALL.
      *> The file named by RICEMATH_CHEM_PROPS_RESULTS holds one R line per row (tab separated:
      *> R, type, function number, case, argument bits, result bits, status, detail), then an END line.
      *> Argument and result bits are IEEE 754 doubles in hex; the f32 rows pass them as COMP-1.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. REPLAY.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT RESULTS ASSIGN TO DYNAMIC WS-PATH
               ORGANIZATION IS LINE SEQUENTIAL
               FILE STATUS IS WS-FS.
       DATA DIVISION.
       FILE SECTION.
       FD RESULTS.
       01 RESULT-LINE PIC X(8192).
       WORKING-STORAGE SECTION.
       COPY RMCPCODE.
       COPY RMCPDET.
       COPY RMCPREC.
       01 WS-PATH PIC X(1024).
       01 WS-FS PIC XX.
       01 TAB-CHAR PIC X VALUE X"09".
       01 F-R PIC X(8).
       01 F-TYPE PIC X(8).
       01 F-NUM PIC X(8).
       01 F-CASE PIC X(8).
       01 F-ARGS PIC X(8192).
       01 F-RES PIC X(2048).
       01 F-STAT PIC X(16).
       01 F-DET PIC X(64).
       01 ARG-AREA.
          05 AB PIC X(8) OCCURS 300 TIMES.
       01 ARG-D REDEFINES ARG-AREA.
          05 A USAGE COMP-2 OCCURS 300 TIMES.
       01 ARG-F.
          05 F USAGE COMP-1 OCCURS 300 TIMES.
       01 OUT-AREA.
          05 OUTB PIC X(8) OCCURS 13 TIMES.
       01 OUT-D REDEFINES OUT-AREA.
          05 OUTD USAGE COMP-2 OCCURS 13 TIMES.
       01 WANT-AREA.
          05 WANTB PIC X(8) OCCURS 13 TIMES.
       01 O64 USAGE COMP-2.
       01 O32 USAGE COMP-1.
       01 RC USAGE BINARY-LONG.
       01 WANT-RC USAGE BINARY-LONG.
       01 NUM USAGE BINARY-LONG.
       01 NA USAGE BINARY-LONG.
       01 NC USAGE BINARY-LONG.
       01 NRES USAGE BINARY-LONG.
       01 NOUT USAGE BINARY-LONG.
       01 NAU USAGE BINARY-DOUBLE UNSIGNED.
       01 NCU USAGE BINARY-DOUBLE UNSIGNED.
       01 NVU USAGE BINARY-DOUBLE UNSIGNED.
       01 ROWS USAGE BINARY-LONG VALUE 0.
       01 BAD USAGE BINARY-LONG VALUE 0.
       01 END-COUNT USAGE BINARY-LONG VALUE -1.
       01 W32-FLAG PIC X VALUE "N".
          88 W32 VALUE "Y".
       01 EOF-FLAG PIC X VALUE "N".
          88 AT-END VALUE "Y".
       01 I USAGE BINARY-LONG.
       01 K USAGE BINARY-LONG.
       01 P2 USAGE BINARY-LONG.
       01 HI USAGE BINARY-LONG.
       01 LO USAGE BINARY-LONG.
       01 V USAGE BINARY-LONG.
       01 POS USAGE BINARY-LONG.
       01 HSTR PIC X(16).
       01 B8 PIC X(8).
       01 HEXCH PIC X.
       01 HEXV USAGE BINARY-LONG.
       01 WS-TXT PIC X(2048).
       01 WS-FLD PIC X(32).
       01 WS-WANT PIC X(32).
       01 SAME-FLAG PIC X.
       01 SHOW-NUM PIC Z(5)9.
       PROCEDURE DIVISION.
       MAIN-PARA.
           ACCEPT WS-PATH FROM COMMAND-LINE
           IF WS-PATH = SPACES
               ACCEPT WS-PATH FROM ENVIRONMENT "RICEMATH_CHEM_PROPS_RESULTS"
           END-IF
           IF WS-PATH = SPACES
               DISPLAY "FAIL: RICEMATH_CHEM_PROPS_RESULTS must name the native fixture results"
               MOVE 1 TO RETURN-CODE
               STOP RUN
           END-IF
           OPEN INPUT RESULTS
           IF WS-FS NOT = "00"
               DISPLAY "FAIL: cannot open results file"
               MOVE 1 TO RETURN-CODE
               STOP RUN
           END-IF
           PERFORM UNTIL AT-END
               READ RESULTS
                   AT END SET AT-END TO TRUE
                   NOT AT END PERFORM ONE-LINE
               END-READ
           END-PERFORM
           CLOSE RESULTS
           IF END-COUNT NOT = ROWS OR ROWS = 0
               DISPLAY "FAIL: END count differs from the rows replayed"
               MOVE 1 TO RETURN-CODE
               STOP RUN
           END-IF
           IF BAD NOT = 0
               MOVE BAD TO SHOW-NUM
               DISPLAY FUNCTION TRIM(SHOW-NUM) " rows differ"
               MOVE 1 TO RETURN-CODE
               STOP RUN
           END-IF
           MOVE ROWS TO SHOW-NUM
           DISPLAY "replay ok: " FUNCTION TRIM(SHOW-NUM) " rows"
           STOP RUN.

       ONE-LINE.
           MOVE SPACES TO F-R F-TYPE F-NUM F-CASE F-ARGS F-RES F-STAT F-DET
           UNSTRING RESULT-LINE DELIMITED BY TAB-CHAR INTO
               F-R F-TYPE F-NUM F-CASE F-ARGS F-RES F-STAT F-DET
           END-UNSTRING
           IF F-R = "END"
               COMPUTE END-COUNT = FUNCTION NUMVAL(F-TYPE)
           ELSE
               PERFORM ONE-ROW
           END-IF.

       ONE-ROW.
           ADD 1 TO ROWS
           IF F-TYPE = "f32"
               SET W32 TO TRUE
           ELSE
               MOVE "N" TO W32-FLAG
           END-IF
           COMPUTE NUM = FUNCTION NUMVAL(F-NUM)
           COMPUTE WANT-RC = FUNCTION NUMVAL(F-STAT)
           MOVE 0 TO NA
           IF F-ARGS(1:1) NOT = "-"
               COMPUTE NA = (FUNCTION LENGTH(FUNCTION TRIM(F-ARGS)) + 1) / 17
           END-IF
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > NA
               COMPUTE POS = (I - 1) * 17 + 1
               MOVE F-ARGS(POS:16) TO HSTR
               PERFORM DECODE-HEX
               MOVE B8 TO AB(I)
           END-PERFORM
           IF W32
               PERFORM VARYING I FROM 1 BY 1 UNTIL I > NA
                   MOVE A(I) TO F(I)
               END-PERFORM
           END-IF
           MOVE NA TO NAU
           MOVE LOW-VALUES TO RM-DETAIL
           MOVE LOW-VALUES TO OUT-AREA
           MOVE 1 TO NOUT
           MOVE -1 TO RC
           PERFORM DISPATCH
           IF RC NOT = WANT-RC
               ADD 1 TO BAD
               DISPLAY "DIFF function " NUM " status " RC " want " WANT-RC
           ELSE
               IF RC = 0
                   PERFORM CHECK-RESULT
               ELSE
                   PERFORM CHECK-DETAIL
               END-IF
           END-IF.

       CHECK-RESULT.
           MOVE 0 TO NRES
           IF F-RES(1:1) NOT = "-"
               COMPUTE NRES = (FUNCTION LENGTH(FUNCTION TRIM(F-RES)) + 1) / 17
           END-IF
           IF NRES NOT = NOUT
               ADD 1 TO BAD
               DISPLAY "DIFF result count, function " NUM
           ELSE
               PERFORM VARYING I FROM 1 BY 1 UNTIL I > NOUT
                   COMPUTE POS = (I - 1) * 17 + 1
                   MOVE F-RES(POS:16) TO HSTR
                   PERFORM DECODE-HEX
                   IF B8 NOT = OUTB(I)
                       ADD 1 TO BAD
                       DISPLAY "DIFF result bits, function " NUM " value " I
                       EXIT PERFORM
                   END-IF
               END-PERFORM
           END-IF.

       CHECK-DETAIL.
           MOVE SPACES TO WS-FLD
           UNSTRING RM-DETAIL-FIELD DELIMITED BY X"00" INTO WS-FLD
           END-UNSTRING
           MOVE F-DET TO WS-WANT
           IF WS-WANT = "-"
               MOVE SPACES TO WS-WANT
           END-IF
           IF WS-FLD NOT = WS-WANT
               ADD 1 TO BAD
               DISPLAY "DIFF detail, function " NUM " " FUNCTION TRIM(WS-FLD)
                   " want " FUNCTION TRIM(WS-WANT)
           END-IF.

       DECODE-HEX.
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > 8
               COMPUTE P2 = 2 * K - 1
               MOVE HSTR(P2:1) TO HEXCH
               PERFORM HEX-DIGIT
               MOVE HEXV TO HI
               COMPUTE P2 = 2 * K
               MOVE HSTR(P2:1) TO HEXCH
               PERFORM HEX-DIGIT
               MOVE HEXV TO LO
               COMPUTE V = HI * 16 + LO
               MOVE FUNCTION CHAR(V + 1) TO B8(9 - K:1)
           END-PERFORM.

       HEX-DIGIT.
           IF HEXCH >= "a"
               COMPUTE HEXV = FUNCTION ORD(HEXCH) - FUNCTION ORD("a") + 10
           ELSE
               COMPUTE HEXV = FUNCTION ORD(HEXCH) - FUNCTION ORD("0")
           END-IF.

       DISPATCH.
           EVALUATE NUM
           WHEN 1
               IF W32
                   CALL "rm_chemprops_cg_tc_f32" USING BY VALUE F(1) BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_cg_tc" USING BY VALUE A(1) BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 2
               IF W32
                   CALL "rm_chemprops_cg_pc_f32" USING BY VALUE F(1) BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_cg_pc" USING BY VALUE A(1) BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 3
               IF W32
                   CALL "rm_chemprops_cg_vc_f32" USING BY VALUE F(1) BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_cg_vc" USING BY VALUE A(1) BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 4
               IF W32
                   CALL "rm_chemprops_cg_tb_f32" USING BY VALUE F(1) BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_cg_tb" USING BY VALUE A(1) BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 5
               IF W32
                   CALL "rm_chemprops_cg_tm_f32" USING BY VALUE F(1) BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_cg_tm" USING BY VALUE A(1) BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 6
               IF W32
                   CALL "rm_chemprops_cg_omega_f32" USING BY VALUE F(1) BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_cg_omega" USING BY VALUE A(1) BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 7
               IF W32
                   CALL "rm_chemprops_rackett_volume_f32" USING BY VALUE F(1) F(2) F(3) F(4) BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_rackett_volume" USING BY VALUE A(1) A(2) A(3) A(4) BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 8
               IF W32
                   CALL "rm_chemprops_rackett_volume_ref_f32" USING BY VALUE F(1) F(2) F(3) F(4) F(5) BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_rackett_volume_ref" USING BY VALUE A(1) A(2) A(3) A(4) A(5) BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 9
               IF W32
                   CALL "rm_chemprops_costald_volume_f32" USING BY VALUE F(1) F(2) F(3) F(4) BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_costald_volume" USING BY VALUE A(1) A(2) A(3) A(4) BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 10
               IF W32
                   CALL "rm_chemprops_dippr_100_f32" USING BY REFERENCE F(1) BY VALUE F(6) BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_dippr_100" USING BY REFERENCE A(1) BY VALUE A(6) BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 11
               IF W32
                   CALL "rm_chemprops_dippr_101_f32" USING BY REFERENCE F(1) BY VALUE F(6) BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_dippr_101" USING BY REFERENCE A(1) BY VALUE A(6) BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 12
               IF W32
                   CALL "rm_chemprops_dippr_102_f32" USING BY REFERENCE F(1) BY VALUE F(5) BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_dippr_102" USING BY REFERENCE A(1) BY VALUE A(5) BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 13
               IF W32
                   CALL "rm_chemprops_dippr_104_f32" USING BY REFERENCE F(1) BY VALUE F(6) BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_dippr_104" USING BY REFERENCE A(1) BY VALUE A(6) BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 14
               IF W32
                   CALL "rm_chemprops_dippr_105_f32" USING BY REFERENCE F(1) BY VALUE F(5) BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_dippr_105" USING BY REFERENCE A(1) BY VALUE A(5) BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 15
               IF W32
                   CALL "rm_chemprops_dippr_106_f32" USING BY REFERENCE F(1) BY VALUE F(6) F(7) BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_dippr_106" USING BY REFERENCE A(1) BY VALUE A(6) A(7) BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 16
               IF W32
                   CALL "rm_chemprops_dippr_107_f32" USING BY REFERENCE F(1) BY VALUE F(6) BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_dippr_107" USING BY REFERENCE A(1) BY VALUE A(6) BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 17
               COMPUTE NC = A(1)
               MOVE NC TO NCU
               COMPUTE NVU = NA - NC - 1
               IF W32
                   CALL "rm_chemprops_group_sum_f32" USING BY REFERENCE F(2) BY VALUE NCU BY REFERENCE F(NC + 2) BY VALUE NVU
                       BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_group_sum" USING BY REFERENCE A(2) BY VALUE NCU BY REFERENCE A(NC + 2) BY VALUE NVU
                       BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 18
               IF W32
                   CALL "rm_chemprops_joback_tb_f32" USING BY VALUE F(1) BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_joback_tb" USING BY VALUE A(1) BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 19
               IF W32
                   CALL "rm_chemprops_joback_tm_f32" USING BY VALUE F(1) BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_joback_tm" USING BY VALUE A(1) BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 20
               IF W32
                   CALL "rm_chemprops_joback_tc_f32" USING BY VALUE F(1) F(2) BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_joback_tc" USING BY VALUE A(1) A(2) BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 21
               IF W32
                   CALL "rm_chemprops_joback_pc_f32" USING BY VALUE F(1) F(2) BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_joback_pc" USING BY VALUE A(1) A(2) BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 22
               IF W32
                   CALL "rm_chemprops_joback_vc_f32" USING BY VALUE F(1) BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_joback_vc" USING BY VALUE A(1) BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 23
               IF W32
                   CALL "rm_chemprops_joback_hf_f32" USING BY VALUE F(1) BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_joback_hf" USING BY VALUE A(1) BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 24
               IF W32
                   CALL "rm_chemprops_joback_gf_f32" USING BY VALUE F(1) BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_joback_gf" USING BY VALUE A(1) BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 25
               IF W32
                   CALL "rm_chemprops_joback_hvap_f32" USING BY VALUE F(1) BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_joback_hvap" USING BY VALUE A(1) BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 26
               IF W32
                   CALL "rm_chemprops_joback_hfus_f32" USING BY VALUE F(1) BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_joback_hfus" USING BY VALUE A(1) BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 27
               IF W32
                   CALL "rm_chemprops_joback_cp_f32" USING BY REFERENCE F(1) BY VALUE F(5) BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_joback_cp" USING BY REFERENCE A(1) BY VALUE A(5) BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 28
               IF W32
                   CALL "rm_chemprops_joback_viscosity_f32" USING BY VALUE F(1) BY REFERENCE F(2) BY VALUE F(4)
                       BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_joback_viscosity" USING BY VALUE A(1) BY REFERENCE A(2) BY VALUE A(4)
                       BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 29
               IF W32
                   CALL "rm_chemprops_lydersen_tc_f32" USING BY VALUE F(1) F(2) BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_lydersen_tc" USING BY VALUE A(1) A(2) BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 30
               IF W32
                   CALL "rm_chemprops_lydersen_pc_f32" USING BY VALUE F(1) F(2) BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_lydersen_pc" USING BY VALUE A(1) A(2) BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 31
               IF W32
                   CALL "rm_chemprops_lydersen_vc_f32" USING BY VALUE F(1) BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_lydersen_vc" USING BY VALUE A(1) BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 32
               IF W32
                   CALL "rm_chemprops_nasa7_cp_r_f32" USING BY REFERENCE F(1) BY VALUE F(8) BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_nasa7_cp_r" USING BY REFERENCE A(1) BY VALUE A(8) BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 33
               IF W32
                   CALL "rm_chemprops_nasa7_h_rt_f32" USING BY REFERENCE F(1) BY VALUE F(8) BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_nasa7_h_rt" USING BY REFERENCE A(1) BY VALUE A(8) BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 34
               IF W32
                   CALL "rm_chemprops_nasa7_s_r_f32" USING BY REFERENCE F(1) BY VALUE F(8) BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_nasa7_s_r" USING BY REFERENCE A(1) BY VALUE A(8) BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 35
               IF W32
                   CALL "rm_chemprops_nasa9_cp_r_f32" USING BY REFERENCE F(1) BY VALUE F(10) BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_nasa9_cp_r" USING BY REFERENCE A(1) BY VALUE A(10) BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 36
               IF W32
                   CALL "rm_chemprops_nasa9_h_rt_f32" USING BY REFERENCE F(1) BY VALUE F(10) BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_nasa9_h_rt" USING BY REFERENCE A(1) BY VALUE A(10) BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 37
               IF W32
                   CALL "rm_chemprops_nasa9_s_r_f32" USING BY REFERENCE F(1) BY VALUE F(10) BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_nasa9_s_r" USING BY REFERENCE A(1) BY VALUE A(10) BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 38
               IF W32
                   CALL "rm_chemprops_shomate_cp_f32" USING BY REFERENCE F(1) BY VALUE F(9) BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_shomate_cp" USING BY REFERENCE A(1) BY VALUE A(9) BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 39
               IF W32
                   CALL "rm_chemprops_shomate_enthalpy_f32" USING BY REFERENCE F(1) BY VALUE F(9) BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_shomate_enthalpy" USING BY REFERENCE A(1) BY VALUE A(9) BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 40
               IF W32
                   CALL "rm_chemprops_shomate_entropy_f32" USING BY REFERENCE F(1) BY VALUE F(9) BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_shomate_entropy" USING BY REFERENCE A(1) BY VALUE A(9) BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 41
               IF W32
                   CALL "rm_chemprops_letsou_stiel_viscosity_f32" USING BY VALUE F(1) F(2) F(3) F(4) F(5)
                       BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_letsou_stiel_viscosity" USING BY VALUE A(1) A(2) A(3) A(4) A(5)
                       BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 42
               IF W32
                   CALL "rm_chemprops_chapman_enskog_viscosity_f32" USING BY VALUE F(1) F(2) F(3) F(4)
                       BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_chapman_enskog_viscosity" USING BY VALUE A(1) A(2) A(3) A(4)
                       BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 43
               IF W32
                   CALL "rm_chemprops_sato_riedel_conductivity_f32" USING BY VALUE F(1) F(2) F(3) F(4)
                       BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_sato_riedel_conductivity" USING BY VALUE A(1) A(2) A(3) A(4)
                       BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 44
               IF W32
                   CALL "rm_chemprops_eucken_conductivity_f32" USING BY VALUE F(1) F(2) F(3) BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_eucken_conductivity" USING BY VALUE A(1) A(2) A(3) BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 45
               IF W32
                   CALL "rm_chemprops_eucken_modified_conductivity_f32" USING BY VALUE F(1) F(2) F(3)
                       BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_eucken_modified_conductivity" USING BY VALUE A(1) A(2) A(3)
                       BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 46
               IF W32
                   CALL "rm_chemprops_antoine_pressure_f32" USING BY VALUE F(1) F(2) F(3) F(4) BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_antoine_pressure" USING BY VALUE A(1) A(2) A(3) A(4) BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 47
               IF W32
                   CALL "rm_chemprops_antoine_temperature_f32" USING BY VALUE F(1) F(2) F(3) F(4)
                       BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_antoine_temperature" USING BY VALUE A(1) A(2) A(3) A(4)
                       BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 48
               IF W32
                   CALL "rm_chemprops_wagner_pressure_f32" USING BY REFERENCE F(1) BY VALUE F(5) F(6) F(7)
                       BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_wagner_pressure" USING BY REFERENCE A(1) BY VALUE A(5) A(6) A(7)
                       BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 49
               IF W32
                   CALL "rm_chemprops_wagner36_pressure_f32" USING BY REFERENCE F(1) BY VALUE F(5) F(6) F(7)
                       BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_wagner36_pressure" USING BY REFERENCE A(1) BY VALUE A(5) A(6) A(7)
                       BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 50
               IF W32
                   CALL "rm_chemprops_lee_kesler_pressure_f32" USING BY VALUE F(1) F(2) F(3) F(4)
                       BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_lee_kesler_pressure" USING BY VALUE A(1) A(2) A(3) A(4)
                       BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 51
               IF W32
                   CALL "rm_chemprops_ambrose_walton_pressure_f32" USING BY VALUE F(1) F(2) F(3) F(4)
                       BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_ambrose_walton_pressure" USING BY VALUE A(1) A(2) A(3) A(4)
                       BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 52
               IF W32
                   CALL "rm_chemprops_acentric_factor_f32" USING BY VALUE F(1) F(2) BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_acentric_factor" USING BY VALUE A(1) A(2) BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 53
               IF W32
                   CALL "rm_chemprops_lee_kesler_acentric_f32" USING BY VALUE F(1) F(2) F(3) BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_lee_kesler_acentric" USING BY VALUE A(1) A(2) A(3) BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 54
               IF W32
                   CALL "rm_chemprops_watson_enthalpy_f32" USING BY VALUE F(1) F(2) F(3) F(4) F(5)
                       BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_watson_enthalpy" USING BY VALUE A(1) A(2) A(3) A(4) A(5)
                       BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 55
               IF W32
                   CALL "rm_chemprops_pitzer_enthalpy_f32" USING BY VALUE F(1) F(2) F(3) BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_pitzer_enthalpy" USING BY VALUE A(1) A(2) A(3) BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 56
               IF W32
                   CALL "rm_chemprops_riedel_enthalpy_f32" USING BY VALUE F(1) F(2) F(3) BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_riedel_enthalpy" USING BY VALUE A(1) A(2) A(3) BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 57
               IF W32
                   CALL "rm_chemprops_chen_enthalpy_f32" USING BY VALUE F(1) F(2) F(3) BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_chen_enthalpy" USING BY VALUE A(1) A(2) A(3) BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN 58
               MOVE SPACES TO WS-TXT
               PERFORM VARYING I FROM 1 BY 1 UNTIL I > NA
                   COMPUTE V = A(I)
                   MOVE FUNCTION CHAR(V + 1) TO WS-TXT(I:1)
               END-PERFORM
               MOVE LOW-VALUES TO RM-RECORD
               IF W32
                   CALL "rm_chemprops_parse_record_f32" USING BY REFERENCE WS-TXT BY VALUE NAU
                       BY REFERENCE RM-RECORD RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_parse_record" USING BY REFERENCE WS-TXT BY VALUE NAU
                       BY REFERENCE RM-RECORD RM-DETAIL RETURNING RC
               END-IF
           WHEN 59
               COMPUTE RM-RECORD-PRESENT = A(1)
               COMPUTE RM-RECORD-FORM = A(2)
               COMPUTE RM-RECORD-COUNT = A(3)
               MOVE A(4) TO RM-RECORD-TMIN
               MOVE A(5) TO RM-RECORD-TMAX
               PERFORM VARYING I FROM 1 BY 1 UNTIL I > 8
                   MOVE A(5 + I) TO RM-RECORD-COEFFICIENT(I)
               END-PERFORM
               IF W32
                   CALL "rm_chemprops_record_eval_f32" USING BY REFERENCE RM-RECORD BY VALUE F(14)
                       BY REFERENCE O32 RM-DETAIL RETURNING RC
               ELSE
                   CALL "rm_chemprops_record_eval" USING BY REFERENCE RM-RECORD BY VALUE A(14)
                       BY REFERENCE O64 RM-DETAIL RETURNING RC
               END-IF
           WHEN OTHER
               MOVE -2 TO RC
           END-EVALUATE
           IF RC = 0
               EVALUATE TRUE
               WHEN NUM = 58
                   MOVE 13 TO NOUT
                   MOVE RM-RECORD-PRESENT TO OUTD(1)
                   MOVE RM-RECORD-FORM TO OUTD(2)
                   MOVE RM-RECORD-COUNT TO OUTD(3)
                   MOVE RM-RECORD-TMIN TO OUTD(4)
                   MOVE RM-RECORD-TMAX TO OUTD(5)
                   PERFORM VARYING I FROM 1 BY 1 UNTIL I > 8
                       MOVE RM-RECORD-COEFFICIENT(I) TO OUTD(5 + I)
                   END-PERFORM
               WHEN W32
                   MOVE O32 TO OUTD(1)
               WHEN OTHER
                   MOVE O64 TO OUTD(1)
               END-EVALUATE
           END-IF.
