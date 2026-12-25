/* The replay unit of the XLL harness (replay.c). */
#ifndef PLATESSHELLS_XLL_REPLAY_H
#define PLATESSHELLS_XLL_REPLAY_H
#include "xll_abi.h"
#include <windows.h>
enum Shape { SHAPE_round, SHAPE_ring, SHAPE_tri, SHAPE_duo, SHAPE_four, SHAPE_cyl, SHAPE_mom, SHAPE_npatch, SHAPE_npoint, SHAPE_aedge, SHAPE_aring, SHAPE_ledge, SHAPE_hledge, SHAPE_pledge, SHAPE_ooff };
/* One typed UDF call for the shape; v holds the numeric arguments in order. */
XLOPER12 *call_udf(int shape, FARPROC address, const double *v);
/* Nonzero when got matches the native status and the wanted numeric bits. */
int compare_result(const XLOPER12 *got, int status, const double *want, int wanted);
/* Returns the number of failures; prints the counts. */
int run_replay(HMODULE module, const char *path);
/* Returns the number of failed checks of the replay field parsers. */
int test_replay_parser(void);
int test_plate_call(int shape, FARPROC address);
int replay_plate_cases(HMODULE module);
int replay_offcentre_cases(HMODULE module);
#endif
