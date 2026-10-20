package {
    import flash.display.MovieClip;
    public class ActivityDates extends MovieClip {
        public function ActivityDates() {
            var cases:Array = [
                ["2026/10/14-00:00:00", new Date(2026, 9, 14).time],
                ["2026/10/26-23:59:59", new Date(2026, 9, 26, 23, 59, 59).time],
                ["2026/9/5-0:00", new Date(2026, 8, 5).time],
                ["2026/10/14-00:00:00 GMT+0800", Date.UTC(2026, 9, 13, 16)],
                ["2026/10/14 00:00:00 GMT-0800", Date.UTC(2026, 9, 14, 8)],
                ["2026/10/14-00:00:00 GMT-0800", Date.UTC(2026, 9, 14, 8)],
                ["Wed Oct 14 00:00:00 GMT-0800 2026", Date.UTC(2026, 9, 14, 8)]
            ];
            for each (var pair:Array in cases) {
                var parsed:Number = new Date(pair[0]).time;
                if (parsed !== pair[1] || Date.parse(pair[0]) !== pair[1]) {
                    trace("ACTIVITY_DATE_FAIL " + pair[0] + " -> " + parsed);
                    return;
                }
            }
            // The shop compares previewTime with server time before requesting
            // its list. An invalid date makes this comparison silently false.
            var preview:Date = new Date("2026/10/14-00:00:00");
            preview.setHours(preview.hoursUTC);
            var serverTime:Number = Date.UTC(2026, 9, 20, 4);
            if (!((preview.time - serverTime) / 1000 < 0)) {
                trace("ACTIVITY_PREVIEW_FILTER_FAIL");
                return;
            }
            for each (var invalid:String in ["2026/10/14-", "2026/10/14--00:00:00", "2026/10/14-bad"]) {
                if (!isNaN(new Date(invalid).time)) {
                    trace("ACTIVITY_INVALID_DATE_ACCEPTED " + invalid);
                    return;
                }
            }
            trace("ACTIVITY_DATES_OK");
        }
    }
}
