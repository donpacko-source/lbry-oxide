# Changes

## 0.8.1

- A second look, Classic: green, close to the LBRY desktop app, with a bar at the top, a page tree instead of tabs and checkboxes instead of sliders. Settings → Appearance → Look, light and dark, also in the phone app. The look so far stays the default
- Saving a large file (a disk image, an archive, a program) begins at once. The node used to put the whole file together first: in memory, and as a second copy on the disk. An 800 MB file took 816 MB of memory, now it is 31 MB and no extra space
- Wallet: balance and payments are there in about half a second. With 44 used addresses and 100 payments it took 12 and 36 seconds before, because the node asked the server one question at a time. Only reading changed, sending works as before
- New page in the documentation: what is new compared to the lbry-sdk, area by area and command by command, and what the lbry-sdk can do and LBRY Oxide cannot (docs/COMPARISON.md, in German docs/VERGLEICH.md)
- Docker: one image for PC, NAS and Raspberry Pi (64-bit) with a compose file and a short guide, docs/DOCKER.md. Checked automatically on both processor types, not yet tried on a real NAS
- The interface now opens on other devices in the home network, with a password: Settings → Access. Off until you turn it on. Addresses from the internet get no answer. Payments, passwords and the 12 words stay locked there unless you allow them
- Network → Census (before: Weight) is new: a curve of how many LBRY Oxide nodes there are, 24 bars per node that show when it was on in the last 24 hours, and how many copies of the videos exist. The node counts by itself every 6 hours. Nodes that take part now also report once an hour that they are on, and name up to 512 of the videos they offer by a short code. You can switch this off at the very bottom of the page
- Creator → Back up → Odysee: find your channel by name or link and preserve it in one step. The page was still explaining the state of several versions ago
- Home page: "Trends" takes far less time to load, it no longer includes videos older than a year
- Channel sizes are counted at once when you want to preserve a channel. The question used to say "counting" for up to 45 seconds
- Links of the form odysee.com/@channel:a/video:b work in the search field, too
- Phone app: the Node page has one sentence at the top and one line per topic, like on the PC. The census is there as well, and articles show lines of text instead of a play symbol
- Node page: the heading above the list of remote ends was still German in the English interface
- Far less memory. What the node had once looked up on the wallet servers stayed in memory for good, now it expires. The lists of your videos and of the entries kept for other nodes take a fraction of the space
- The library asked the wallet server about every single video each time the page opened. Now it asks only about those on screen, and dates it looked up once are kept
- Titles, pictures and channels no longer disappear from a library of more than 500 videos after browsing
- Videos over about 11 GB were missing from your own library
- After a start with a large library your videos are listed right away. The node used to open every single file in its folder first, although it had saved an index

## 0.8.0

- Share what you watch: the node asks once, at the first start. With a Yes, watched videos stay until the space is needed, and other LBRY Oxide nodes download them straight from you, even with a closed port. Phones share on Wi-Fi only, at most 2 GB a day. Without a Yes, what you only watched is never offered. With it, everything complete on your node is, and your IP address is public next to it
- Much faster: channels, years and search need far fewer round trips to the wallet server. Lists you saw a short while ago are there at once and refresh alongside, and the next pages are already waiting. The home page opens with its last picture, nothing jumps while pages open, and going back is instant. The phone app starts with its last list, too
- Preview pictures no longer stay empty when many are needed at once
- Deleting a video while it is still downloading now stops the download
- Your visibility in the network and viewer mode apply at once, without a restart
- The daily limit for sharing keeps counting after a restart
- Guests with English as their language now see the interface in English
- Seeders work without an open port and without a bridge: other LBRY Oxide nodes download straight from them, even if both routers are closed. The seeder lists its complete videos in the LBRY network with its IP address, like every LBRY seeder. If you were a seeder before, the node asks you once. Several devices behind the same router work side by side
- Every download also looks for such seeders. Relay servers only help to connect, no video data passes through them. If no direct path can be made, as in some mobile networks without IPv6, the node downloads elsewhere
- Network → Iroh → Ways: two switches, "Fetch directly" and "Share directly", replace the three test switches
- A node whose second address gets no answers, for example in a mobile network after many requests, no longer loses its contacts for two hours

## 0.7.9

- Mac app: node, trading and studio for macOS 13 or later, one file for Apple and Intel processors. macOS stops the first start because the app is not registered with Apple, the handbook shows how to allow it
- Node page: one sentence at the top says whether everything is fine and, if not, why. Below it there is one line per topic, the details unfold in place
- The pages Node and Storage no longer count all files in the blob folder again and again. With a large library that kept a processor busy for as long as the storage page was open
- Copy diagnostics now also contains the peak values
- When GitHub refuses the download of the trading program for a moment, the node tries again by itself
- The interface did not open at all in Safari before version 16.4. The cause is gone, but it has not been tried on such a device

## 0.7.8

- New versions: the bell, the Node page and a notification on the phone tell you when there is one. The node checks once a day at GitHub. It never installs anything by itself, and you can switch it off in the settings
- Channels: every page used to lack two of its twelve entries, and on the phone the list ended after 10,000. Now nothing is missing, back to the oldest entry
- Channels show their real numbers, also above 10,000. The tabs Videos and Articles each show only what belongs there, and the years go back to 2005
- Software projects in channels are found again, playlists and the library load more than ten entries at once
- Articles no longer show the first picture twice. Links in channel descriptions can be clicked
- The menu of a channel says what the two choices do: load all videos once, or preserve the whole channel for good
- Windows app: links to websites open in your browser. Until now a click did nothing
- Faster first delivery: pieces the node has just downloaded or already checked go out without being checked again
- Node page: the figures for the last 24 hours now hold across a restart. Until now they started at 0 with every restart
- The list of remote ends says why someone took nothing: only asked, not here, or aborted because another source was faster. Other LBRY Oxide nodes are marked as such, and your own node no longer shows up in it

## 0.7.7

- Preserve long-term: tap the shield under a video and the node keeps it for good. It downloads all of it, never deletes it automatically, checks it every 30 days (off by default on phones) and shows how many other nodes still have it. A new tab in the library lists everything, the rarest first
- Preserve a whole channel, including what it publishes later. You see beforehand how much space it takes, and nothing else is deleted for it
- Your own uploads now stay when the storage limit is reached and the oldest videos are deleted automatically
- Windows: one switch allows the node in Windows Firewall, for this program only, and takes the permission back. It also lifts the block that Windows sets when the question at the first start was cancelled
- The node asks the router for the DHT port (UDP 5557) too, not only for the video port
- The page Network → Iroh → Ways shows whether the router opened the port
- Channel pictures without an image: a name that starts with an emoji shows it whole instead of a broken character

## 0.7.6

- Windows app: no more console windows flashing up. The trading engine (KDF) runs in the background and ends with the app
- On a computer the app starts maximised, the side menu stays open, and text, content and tiles are larger. Your own settings stay as they are, phones and tablets look the same as before
- The load button on each video shows how far the download is and when it is done
- If a source lacks a single piece, the download goes on with the rest instead of stopping there
- Your videos are easier to find for others: the node only makes entries at nodes that everyone can reach, renews them every 6 hours, and can no longer be hidden for good by a single lost packet
- After a change of internet address the node enters everything again at once
- Finished downloads are reported to the bridge at once instead of after up to 5 minutes

## 0.7.5

- Android app: node, trading and studio on phones with Android 7 or later (64-bit)
- On Android the node only answers the app itself, other apps on the phone cannot reach it

## 0.7.4

- First public version for Windows, Linux and Raspberry Pi
