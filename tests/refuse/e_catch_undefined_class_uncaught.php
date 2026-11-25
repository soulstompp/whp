<?php
try { throw new Exception("not matched"); } catch (NoSuchClass $e) { echo "never\n"; } // refused here
