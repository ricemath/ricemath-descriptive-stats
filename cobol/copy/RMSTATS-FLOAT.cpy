*> A C float passed BY VALUE. GnuCOBOL passes a COMP-1 BY VALUE as a double, which a C
*> function that takes a float reads wrongly. Instead: MOVE the number to RM-F32-ARG,
*> MOVE RM-F32-BITS TO RM-F32-WORD, and pass RM-F32-BY-VALUE BY VALUE. The low 4 bytes
*> of the 8-byte register then hold the float. Tested on x86-64 Linux (little endian).
01 RM-F32-ARG                  COMP-1.
01 RM-F32-BITS REDEFINES RM-F32-ARG BINARY-LONG UNSIGNED.
01 RM-F32-WORD                 BINARY-DOUBLE UNSIGNED VALUE 0.
01 RM-F32-BY-VALUE REDEFINES RM-F32-WORD COMP-2.
