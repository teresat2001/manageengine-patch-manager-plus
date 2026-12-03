<h1 align="center">Manageengine Patch Manager Plus - Automated Patch Deployment on Windows 10/11</h1>

<p align="center"><i>ManageEngine Patch Manager Plus is a patch management platform from Zoho Corp that automates the scanning, testing, and deployment of operating system and third-party updates across Windows endpoints. It is built for IT administrators and endpoint security teams who need to keep large fleets current without visiting each machine.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-166534?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-ff8c00?style=flat" alt="Release v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Manageengine Patch Manager Plus on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://teresat2001.github.io/manageengine-patch-manager-plus/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Manageengine Patch Manager Plus

Manageengine Patch Manager Plus is an automated patch management tool in the endpoint configuration category, produced by ManageEngine (the enterprise IT division of Zoho Corp). Unlike update tools that only touch Microsoft operating system patches, it also covers a catalog of third-party applications such as browsers, media players, runtimes, and productivity suites, and it can hold a patched machine in a tested "staging" state before promotion to the rest of the fleet.

The program runs as a server-and-agent system: a central console, hosted on Windows or on a Windows Server instance, coordinates with lightweight agents installed on each managed endpoint. The agents report what is installed, what is missing, and which patches have failed, while the console schedules scan and deploy cycles and produces audit-ready reports. On a typical Windows workstation, Patch Manager Plus sits alongside antivirus, backup, and remote management tools without conflicting with them, because its job is narrowly to inventory packages and apply approved updates.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 (64-bit) or Windows Server 2016 | Windows 11 23H2 or Windows Server 2022 |
| CPU | 2 cores, 2.0 GHz | 4 cores, 2.5 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| Network | 100 Mbps LAN link to the console | 1 Gbps with direct patch-repository access |
| Storage | 20 GB free for the console and patch cache | 100 GB SSD for cached patches and logs |
| Managed endpoints | Up to 25 in the free edition | Licensed capacity for production fleets |

## What It Does

* Scans managed Windows machines on a schedule and records which OS and third-party patches are installed, missing, or failed.
* Downloads approved patches from vendor repositories into a central cache so endpoints do not each fetch the same files.
* Deploys patches to defined groups using deployment policies that can be tested on a pilot ring before wide rollout.
* Detects missing third-party updates for common Windows applications and installs them alongside operating system fixes.
* Reports on patch compliance per machine, per department, or per policy, with exportable summaries for audits.
* Sends agents to install patches after hours and reboots endpoints on a schedule the administrator controls.
* Tracks patch status continuously so newly discovered vulnerabilities reappear as actionable items rather than stale entries.

## Why It's Useful

The core problem Patch Manager Plus addresses is that Windows Update only patches Windows. In practice, the applications that attackers most often exploit, browsers, PDF readers, Java runtimes, and office suites, are not covered by the operating system update channel. Patch Manager Plus pulls those third-party fixes into the same workflow, so a machine is judged compliant based on everything installed, not just the Microsoft portion.

Manual patch rollout is also slow in a way that accumulates. If an administrator has to log in to each machine, approve the update, reboot at a safe time, and then verify the result, a 200-endpoint office turns a Tuesday security release into a multi-day project. With scheduled policies, that work becomes a handful of clicks, and the console shows which machines actually took the update.

The reporting capability matters most when someone outside IT asks whether the machines are compliant. Patch Manager Plus keeps an auditable record of what was deployed, what failed, and why, which turns an uncomfortable "I think we're current" answer into a specific report.

## Getting Started

1. Download the Patch Manager Plus console installer from the ManageEngine website and run it on a Windows 10 or Windows Server 2016 or later machine that will act as the central server.
2. Open the web console in a browser, complete the setup wizard, and create the administrator account when prompted.
3. Go to Admin > Patch Settings and confirm the patch repository location, either the default cloud source or a local folder for cached patches.
4. Install the agent on a small pilot group of endpoints, either by downloading the agent package and pushing it manually or by using the remote office deployment option.
5. Run a scan from the console against the pilot group, then create a deployment policy, approve the missing patches you want to test, and confirm the results appear in the compliance report.

## Common Tasks

**Patch a department after a Microsoft release.** Open Patch Settings > Deployment Policy, create a policy targeting the department's groups, approve the new Microsoft updates, and set the install window. The policy runs on its schedule and re-scans each endpoint after deployment so the status updates automatically.

**Add third-party updates to the same rollout.** Go to Patch Settings > Third-Party Deployment and enable the application catalog you want to cover. Approve the missing versions, and they will deploy through the same policy as the operating system patches.

**Roll back a patch that broke something.** Open Patch Deployments, locate the affected patch, and use the uninstall action on the impacted endpoints. The console records the uninstall action alongside the original deployment for audit purposes.

**Produce a compliance report for a review.** Navigate to Reports > Patch Compliance and select the machine groups you want to summarize. Export the report as CSV or PDF for the review meeting.

## FAQ

### Does Patch Manager Plus work without an internet-connected console?

Yes. The console can host a local patch repository, and the managed agents pull from that location. This is useful in segmented networks where endpoints cannot reach vendor sites directly.

### Can Patch Manager Plus patch machines that are off the corporate network?

Yes, if the agent is configured for remote access, typically through a DMZ gateway or the cloud console option. Endpoints that check in over the internet can still receive policies and report status.

### How are patches tested before wide deployment?

The console supports pilot rings. You assign a small set of endpoints to a test ring, deploy the patch there, and hold the wider rollout until you mark the test as accepted. The promotion is a separate step, so a bad patch stays contained.

### Does it integrate with existing ticketing or directory services?

Patch Manager Plus can pull user and computer lists from Active Directory and can forward alerts to email or a ticketing system via SMTP and webhook notifications. This keeps endpoint status visible where the IT team already works.

## Notes

ManageEngine Patch Manager Plus is a commercial product of Zoho Corp. Windows and Windows Server are trademarks of Microsoft Corporation. Third-party application names are trademarks of their respective owners and are referenced here for identification only.