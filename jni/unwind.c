// The engine is built with panic=abort, so nothing unwinds. Rust's std still names the unwinder: these say "no frames".
typedef unsigned long W;
int _Unwind_RaiseException(void *e) { return 5; }
void _Unwind_Resume(void *e) { __builtin_trap(); }
void _Unwind_DeleteException(void *e) {}
int _Unwind_Backtrace(void *f, void *a) { return 5; }
W _Unwind_GetIP(void *c) { return 0; }
W _Unwind_GetIPInfo(void *c, int *b) { if (b) *b = 0; return 0; }
W _Unwind_GetCFA(void *c) { return 0; }
W _Unwind_GetRegionStart(void *c) { return 0; }
W _Unwind_GetTextRelBase(void *c) { return 0; }
W _Unwind_GetDataRelBase(void *c) { return 0; }
void *_Unwind_GetLanguageSpecificData(void *c) { return 0; }
void *_Unwind_FindEnclosingFunction(void *p) { return 0; }
void _Unwind_SetGR(void *c, int i, W v) {}
void _Unwind_SetIP(void *c, W v) {}
