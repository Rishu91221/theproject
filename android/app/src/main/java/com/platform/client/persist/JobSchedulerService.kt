package com.platform.client.persist

import android.app.job.JobParameters
import android.app.job.JobService
import android.content.Intent
import android.os.Build
import com.platform.client.ImplantService

class JobSchedulerService : JobService() {
    override fun onStartJob(params: JobParameters): Boolean {
        val i = Intent(this, ImplantService::class.java)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            startForegroundService(i)
        } else {
            startService(i)
        }
        jobFinished(params, false)
        return true
    }

    override fun onStopJob(params: JobParameters): Boolean = true
}
