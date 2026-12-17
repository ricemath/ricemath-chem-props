      *> Status kinds and detail bits of ricemath_chemprops.h.
      *> A code has the kind in its low byte (0 is success). A failure at
      *> parameter position p (counted from 0) has code kind + 256 * (p + 1).
       78 RM-CHEMPROPS-OK VALUE 0.
       78 RM-CHEMPROPS-INVALID-INPUT VALUE 1.
       78 RM-CHEMPROPS-NO-VALUE VALUE 2.
       78 RM-CHEMPROPS-NULL-POINTER VALUE 3.
       78 RM-CHEMPROPS-PANIC VALUE 4.
       78 RM-CHEMPROPS-UNKNOWN-ERROR VALUE 5.
       78 RM-CHEMPROPS-DETAIL-EXPECTED VALUE 1.
       78 RM-CHEMPROPS-DETAIL-FOUND VALUE 2.
       78 RM-CHEMPROPS-DETAIL-INDEX VALUE 4.
       78 RM-CHEMPROPS-DETAIL-EXPECTED-VALUE VALUE 8.
       78 RM-CHEMPROPS-DETAIL-FOUND-VALUE VALUE 16.
