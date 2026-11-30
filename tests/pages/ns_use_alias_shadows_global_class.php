<?php namespace A { class Exception {} } namespace { use A\Exception; var_dump(new Exception); }
