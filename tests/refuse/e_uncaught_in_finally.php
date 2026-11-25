<?php
try { echo "try\n"; throw new Exception("from try"); } finally { echo "finally\n"; throw new LogicException("from finally"); } // refused here
