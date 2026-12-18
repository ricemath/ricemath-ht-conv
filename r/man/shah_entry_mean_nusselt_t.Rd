\name{shah_entry_mean_nusselt_t}
\alias{shah_entry_mean_nusselt_t}
\alias{shah_entry_mean_nusselt_t_f32}
\title{shah_entry_mean_nusselt_t}
\description{
Tells you the mean heat transfer as fluid warms or cools along a tube with smooth flow. Use it when the speed pattern across the tube has already settled.
}
\usage{
shah_entry_mean_nusselt_t(re, pr, d_over_l)
shah_entry_mean_nusselt_t_f32(re, pr, d_over_l)
}
\arguments{
\item{re}{Input of shah_entry_mean_nusselt_t. See the README for its unit and limits.}
\item{pr}{Input of shah_entry_mean_nusselt_t. See the README for its unit and limits.}
\item{d_over_l}{Input of shah_entry_mean_nusselt_t. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
