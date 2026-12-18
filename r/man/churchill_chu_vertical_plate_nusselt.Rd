\name{churchill_chu_vertical_plate_nusselt}
\alias{churchill_chu_vertical_plate_nusselt}
\alias{churchill_chu_vertical_plate_nusselt_f32}
\title{churchill_chu_vertical_plate_nusselt}
\description{
Tells you how well heat moves between a tall wall and the still air or liquid next to it. Use it for a hot or cold wall, from a smooth to a rough flow.
}
\usage{
churchill_chu_vertical_plate_nusselt(ra, pr)
churchill_chu_vertical_plate_nusselt_f32(ra, pr)
}
\arguments{
\item{ra}{Input of churchill_chu_vertical_plate_nusselt. See the README for its unit and limits.}
\item{pr}{Input of churchill_chu_vertical_plate_nusselt. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
