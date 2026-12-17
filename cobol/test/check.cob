      *> Checks the calls that the fixture replay does not cover, and that a rejected input
      *> gives a status without stopping the process.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CHECK.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY RMCPCODE.
       COPY RMCPDET.
       COPY RMCPREC.
       01 RC USAGE BINARY-LONG.
       01 KIND USAGE BINARY-LONG.
       01 CODE-IN USAGE BINARY-LONG.
       01 FLAG USAGE BINARY-LONG.
       01 OUT64 USAGE COMP-2.
       01 OUT32 USAGE COMP-1.
       01 X64 USAGE COMP-2.
       01 X32 USAGE COMP-1.
       01 PTR USAGE POINTER.
       01 KEY-LEN USAGE BINARY-DOUBLE UNSIGNED.
       01 KEY-GOOD PIC X(27) VALUE "BSYNRYMUTXBXSQ-UHFFFAOYSA-N".
       01 KEY-BAD PIC X(27) VALUE "bsynrymutxbxsq-uhfffaoysa-n".
       01 PROBLEMS USAGE BINARY-LONG VALUE 0.
       LINKAGE SECTION.
       01 C-TEXT PIC X(64).
       PROCEDURE DIVISION.
       MAIN-PARA.
           CALL "rm_chemprops_version" RETURNING PTR
           IF PTR = NULL
               PERFORM FAILED
           ELSE
               SET ADDRESS OF C-TEXT TO PTR
               IF C-TEXT(1:1) < "0" OR C-TEXT(1:1) > "9"
                   PERFORM FAILED
               END-IF
           END-IF

           MOVE 0 TO FLAG
           MOVE LOW-VALUES TO RM-DETAIL
           MOVE 27 TO KEY-LEN
           CALL "rm_chemprops_is_inchikey" USING BY REFERENCE KEY-GOOD
               BY VALUE KEY-LEN BY REFERENCE FLAG RM-DETAIL RETURNING RC
           IF RC NOT = RM-CHEMPROPS-OK OR FLAG NOT = 1
               PERFORM FAILED
           END-IF
           CALL "rm_chemprops_is_inchikey_f32" USING BY REFERENCE KEY-BAD
               BY VALUE KEY-LEN BY REFERENCE FLAG RM-DETAIL RETURNING RC
           IF RC NOT = RM-CHEMPROPS-OK OR FLAG NOT = 0
               PERFORM FAILED
           END-IF

      *> A rejected input: the caller gets a status and the process goes on.
           MOVE -1.0 TO X64
           MOVE LOW-VALUES TO RM-DETAIL
           CALL "rm_chemprops_cg_tc" USING BY VALUE X64
               BY REFERENCE OUT64 RM-DETAIL RETURNING RC
           IF RC = RM-CHEMPROPS-OK
               PERFORM FAILED
           END-IF
           CALL "rm_chemprops_error_kind" USING BY VALUE RC RETURNING KIND
           IF KIND NOT = RM-CHEMPROPS-INVALID-INPUT
               PERFORM FAILED
           END-IF
           MOVE -1.0 TO X32
           CALL "rm_chemprops_cg_tc_f32" USING BY VALUE X32
               BY REFERENCE OUT32 RM-DETAIL RETURNING RC
           IF RC = RM-CHEMPROPS-OK
               PERFORM FAILED
           END-IF

      *> A required null pointer gives the null-pointer kind.
           MOVE 100.0 TO X64
           CALL "rm_chemprops_cg_tc" USING BY VALUE X64
               BY VALUE 0 BY VALUE 0 RETURNING RC
           CALL "rm_chemprops_error_kind" USING BY VALUE RC RETURNING KIND
           IF KIND NOT = RM-CHEMPROPS-NULL-POINTER
               PERFORM FAILED
           END-IF

      *> The name of a kind is a static C string.
           MOVE RM-CHEMPROPS-INVALID-INPUT TO CODE-IN
           CALL "rm_chemprops_error_kind_name" USING BY VALUE CODE-IN RETURNING PTR
           IF PTR = NULL
               PERFORM FAILED
           END-IF

      *> A good call gives a value.
           MOVE 100.0 TO X64
           CALL "rm_chemprops_cg_tc" USING BY VALUE X64
               BY REFERENCE OUT64 RM-DETAIL RETURNING RC
           IF RC NOT = RM-CHEMPROPS-OK OR OUT64 < 834.0 OR OUT64 > 835.0
               PERFORM FAILED
           END-IF

           IF PROBLEMS NOT = 0
               DISPLAY "check FAILED"
               MOVE 1 TO RETURN-CODE
           ELSE
               DISPLAY "check ok"
           END-IF
           STOP RUN.

       FAILED.
           ADD 1 TO PROBLEMS
           DISPLAY "check problem: status " RC " kind " KIND.
