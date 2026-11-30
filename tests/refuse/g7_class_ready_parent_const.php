<?php
class P { const PC = UNDEF_P; } // refused here
class C extends P { const CC = UNDEF_C; }
new C;
