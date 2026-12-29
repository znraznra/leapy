# Radio

[Back to the technical reference](../TECHNICAL.md)

## Radio

- **Play.** A single click on a station highlights it. A double-click plays it. The Station menu (right-click) also plays it.
- **Stations.** The player has no built-in stations.
  - To add a station, give a name, a stream address and, if you want, a genre and a logo. The logo can be a picture address or a file (PNG or JPEG). You can also import `.m3u` or `.json`. You can export both formats.
  - You can edit, delete, make favourite and reorder saved stations. The move buttons are hidden while you type a filter.
- **Find stations.** This search uses [radio-browser.info](https://www.radio-browser.info/). You can search by name, genre and country. The homepage of the directory says that the data is public domain and the software is GPL.
  - The player contacts the directory only when you press Search, Show more or the update button. The User-Agent holds the name and version of the player and nothing else.
  - You can play a result without saving it, or add it.
- **Update.** An update brings the stations that came from the directory up to date. It keeps their order and favourites.
  - If the directory no longer lists a station, the player keeps the station as it was.
  - If the directory lists a station but its address now fails the address check below, the player removes the station. The note says how many stations it removed.
  - The player checks and updates each of the stations that share one address. Only search results leave out repeats.
  - If you edit the name, address, genre or logo of such a station, it detaches from the directory. Updates then leave it alone.
- **Retries.** If a station that played then stops, the player tries it again after 2, 5, 10, 20 and 30 seconds. The player does not retry a station that never played. A notice says that the station could not be played. If a station played for a minute, it gets all the tries again.
- **Downloads.** Directory requests and logo downloads go through `curl` (a package dependency). The player ignores `.curlrc`, sets size and time limits, and uses HTTPS only for the directory.
  - The player fetches logos when you add, save or update a station. It also fetches a logo when a station plays and has no logo on this computer. This includes a search result on trial.
  - The player keeps logos in `~/.config/dev.lapinux.Leapy/logos/`. When you open the player, it contacts nothing.
  - Search results show no logos.
- **Address checks.** These checks apply to what the directory sends (search results and updates). They do not apply to addresses that you type or import.
  - The player leaves out directory addresses that are not public http or https addresses.
  - The player looks up host names when it makes a list. It drops a station or logo when the name points at a private address.
  - On an update, if the player refuses a logo, it does not replace it with the saved logo.
  - If a name cannot be looked up (an error, or no answer in 5 seconds), the player keeps its address.
  - The player does not catch a name that changes its answer afterwards.
- **What shows while a station plays.**
  - If the stream title names a song, the player shows the title. The artist and the name of the station are under it. The media controls of the desktop get the name of the station as the album.
  - The stream title can name no song in these cases: it is empty; it repeats the name of the station; it is a file name or address such as `radio.mp3`; or it is a stand-in such as "Unknown" or the llama placeholder that some servers send. In these cases, the player shows the saved name of the station. The genre and country are under it, and the logo is shown.
  - The player never shows the file name or the tags of the stream for a station.
  - A search result on trial shows what the directory gave for it.
  - The country comes from the directory. The player saves it with the station and keeps it when you edit the station. Stations that you add yourself have no country.
  - If you change the address of the station that plays, the player keeps the old station on screen until it plays the new address.
  - If you open a stream by its address (not as a station) and the stream sends a stream title, the media controls of the desktop get it as the title.
